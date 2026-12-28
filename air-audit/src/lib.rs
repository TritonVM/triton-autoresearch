#![recursion_limit = "2048"]

//! Mechanized AIR audit of the Lookup Argument between the Processor Table
//! and the Hash Table of Triton VM.
//!
//! The method follows section “Mechanize it” of `audit-air-soundness.md` in
//! this repository. This library holds the shared machinery:
//!
//! - an honest trace of a small program, assembled from the
//!   [`AlgebraicExecutionTrace`] into the master-table layout of the AIR, with
//!   the three auxiliary columns under audit computed here from their
//!   specification (not by the prover's code, which is private to `triton-vm`),
//! - the constraints of `triton-air` as [`ConstraintCircuit`]s, and their
//!   support (the set of trace cells a constraint reads),
//! - the univariate restriction of a set of constraints to one trace cell, and
//!   a check that its common roots lie in a given finite set.
//!
//! The constraints are those of `triton-air` before degree lowering. Degree
//! lowering replaces products by new columns and adds one constraint per new
//! column that fixes it to the product; the tests here assume that this
//! preserves the set of satisfying assignments.

use std::collections::HashSet;

pub use num_traits::ConstOne;
pub use num_traits::ConstZero;
pub use num_traits::One;
pub use num_traits::Zero;

use air::AIR;
use air::challenge_id::ChallengeId;
use air::cross_table_argument::GrandCrossTableArg;
use air::table::hash::HashTable;
use air::table::hash::HashTableMode;
use air::table::hash::MONTGOMERY_MODULUS;
use air::table::processor::ProcessorTable;
use air::table_column::HashAuxColumn;
use air::table_column::HashMainColumn;
use air::table_column::MasterAuxColumn;
use air::table_column::MasterMainColumn;
use air::table_column::ProcessorAuxColumn;
use air::table_column::ProcessorMainColumn;
use constraint_circuit::CircuitExpression;
use constraint_circuit::ConstraintCircuit;
use constraint_circuit::ConstraintCircuitBuilder;
use constraint_circuit::DualRowIndicator;
use constraint_circuit::InputIndicator;
use constraint_circuit::SingleRowIndicator;
use ndarray::Array2;
use ndarray::s;
use strum::EnumCount;
use strum::IntoEnumIterator;
use triton_vm::aet::AlgebraicExecutionTrace;
use triton_vm::isa::instruction::Instruction;
use triton_vm::prelude::*;
use triton_vm::twenty_first::math::polynomial::Polynomial;

pub type BFE = BFieldElement;
pub type XFE = XFieldElement;
pub type Dual = ConstraintCircuit<DualRowIndicator>;
pub type Single = ConstraintCircuit<SingleRowIndicator>;
pub type Poly = Polynomial<'static, XFE>;

pub const NUM_MAIN: usize = air::table::NUM_MAIN_COLUMNS;
pub const NUM_AUX: usize = air::table::NUM_AUX_COLUMNS;

// ---------------------------------------------------------------------------
// Challenges

/// Pseudo-random challenges, one per [`ChallengeId`], derived with Tip5 from
/// `seed`. Derived challenges (program digest, terminals) are random too:
/// none of the constraints audited here reads them.
pub fn challenges(seed: u64) -> Vec<XFE> {
    (0..ChallengeId::COUNT)
        .map(|i| {
            let d = Tip5::hash_varlen(&[bfe!(seed), bfe!(i as u64)]);
            XFE::new([d.0[0], d.0[1], d.0[2]])
        })
        .collect()
}

pub fn pseudo_random_xfe(seed: u64) -> XFE {
    let d = Tip5::hash_varlen(&[bfe!(0xadd_u64), bfe!(seed)]);
    XFE::new([d.0[0], d.0[1], d.0[2]])
}

// ---------------------------------------------------------------------------
// Constraints

fn consume<II: InputIndicator>(
    cs: Vec<constraint_circuit::ConstraintCircuitMonad<II>>,
) -> Vec<ConstraintCircuit<II>> {
    cs.into_iter().map(|c| c.consume()).collect()
}

pub struct Constraints {
    pub initial: Vec<Single>,
    pub consistency: Vec<Single>,
    pub transition: Vec<Dual>,
    pub terminal: Vec<Single>,
}

pub fn hash_constraints() -> Constraints {
    let s = ConstraintCircuitBuilder::new();
    let d = ConstraintCircuitBuilder::new();
    Constraints {
        initial: consume(HashTable::initial_constraints(&s)),
        consistency: consume(HashTable::consistency_constraints(&s)),
        transition: consume(HashTable::transition_constraints(&d)),
        terminal: consume(HashTable::terminal_constraints(&s)),
    }
}

pub fn processor_constraints() -> Constraints {
    let s = ConstraintCircuitBuilder::new();
    let d = ConstraintCircuitBuilder::new();
    Constraints {
        initial: consume(ProcessorTable::initial_constraints(&s)),
        consistency: consume(ProcessorTable::consistency_constraints(&s)),
        transition: consume(ProcessorTable::transition_constraints(&d)),
        terminal: consume(ProcessorTable::terminal_constraints(&s)),
    }
}

pub fn cross_table_terminal_constraints() -> Vec<Single> {
    let s = ConstraintCircuitBuilder::new();
    consume(GrandCrossTableArg::terminal_constraints(&s))
}

/// The trace cells that `circuit` reads.
pub fn support<II: InputIndicator>(circuit: &ConstraintCircuit<II>) -> HashSet<II> {
    fn collect<II: InputIndicator>(c: &ConstraintCircuit<II>, acc: &mut HashSet<II>) {
        match &c.expression {
            CircuitExpression::Input(i) => {
                acc.insert(*i);
            }
            CircuitExpression::BinOp(_, l, r) => {
                collect(&l.borrow(), acc);
                collect(&r.borrow(), acc);
            }
            _ => {}
        }
    }
    let mut acc = HashSet::new();
    collect(circuit, &mut acc);
    acc
}

/// The constraints among `cs`, with their indices, that read any of `cells`.
pub fn reading<'a, II: InputIndicator>(
    cs: &'a [ConstraintCircuit<II>],
    cells: &[II],
) -> Vec<(usize, &'a ConstraintCircuit<II>)> {
    cs.iter()
        .enumerate()
        .filter(|(_, c)| {
            let sup = support(c);
            cells.iter().any(|cell| sup.contains(cell))
        })
        .collect()
}

/// The constraints among `cs`, with their indices, that read nothing outside
/// `cells` (and read at least one cell).
pub fn supported_in<'a, II: InputIndicator>(
    cs: &'a [ConstraintCircuit<II>],
    cells: &[II],
) -> Vec<(usize, &'a ConstraintCircuit<II>)> {
    cs.iter()
        .enumerate()
        .filter(|(_, c)| {
            let sup = support(c);
            !sup.is_empty() && sup.iter().all(|i| cells.contains(i))
        })
        .collect()
}

/// Evaluate `circuit` on a window of rows (1 row for single-row constraints,
/// 2 for transition constraints).
pub fn eval<II: InputIndicator>(
    circuit: &ConstraintCircuit<II>,
    main: &Array2<BFE>,
    aux: &Array2<XFE>,
    ch: &[XFE],
) -> XFE {
    circuit.evaluate(main.view(), aux.view(), ch)
}

/// The indices (as given in `cs`) of the constraints that do not vanish.
pub fn violated<II: InputIndicator>(
    cs: &[(usize, &ConstraintCircuit<II>)],
    main: &Array2<BFE>,
    aux: &Array2<XFE>,
    ch: &[XFE],
) -> Vec<usize> {
    cs.iter()
        .filter(|(_, c)| !eval(c, main, aux, ch).is_zero())
        .map(|(i, _)| *i)
        .collect()
}

// ---------------------------------------------------------------------------
// Univariate restriction and confinement

/// A trace cell of a window: `(row, column)`, where the column is a master
/// index and `main` tells whether it is a main or an auxiliary column.
#[derive(Debug, Copy, Clone)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    pub main: bool,
}

impl Cell {
    pub fn main(row: usize, col: usize) -> Self {
        Self {
            row,
            col,
            main: true,
        }
    }
    pub fn aux(row: usize, col: usize) -> Self {
        Self {
            row,
            col,
            main: false,
        }
    }
}

/// The polynomial in the value of `cell` that `circuit` restricts to when all
/// other cells keep their values in `main` and `aux`. Main cells take base
/// field values, so they are interpolated on base field points; the degree of
/// the circuit bounds the degree in one variable.
pub fn univariate<II: InputIndicator>(
    circuit: &ConstraintCircuit<II>,
    main: &Array2<BFE>,
    aux: &Array2<XFE>,
    ch: &[XFE],
    cell: Cell,
) -> Poly {
    let degree = circuit.degree().max(0) as usize;
    let xs = (0..=degree as u64).map(|k| bfe!(k)).collect::<Vec<_>>();
    let ys = xs
        .iter()
        .map(|&x| {
            let mut m = main.clone();
            let mut a = aux.clone();
            if cell.main {
                m[[cell.row, cell.col]] = x;
            } else {
                a[[cell.row, cell.col]] = x.lift();
            }
            eval(circuit, &m, &a, ch)
        })
        .collect::<Vec<_>>();
    let xs = xs.into_iter().map(|x| x.lift()).collect::<Vec<_>>();
    Polynomial::interpolate(&xs, &ys)
}

fn is_zero_poly(p: &Poly) -> bool {
    p.degree() < 0
}

pub fn gcd(a: Poly, b: Poly) -> Poly {
    if is_zero_poly(&a) {
        return b;
    }
    if is_zero_poly(&b) {
        return a;
    }
    Polynomial::xgcd(a, b).0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confinement {
    /// Every field element satisfies all the constraints.
    Unconfined,
    /// Some root lies outside the given set; the common divisor is returned.
    Escapes(Poly),
    /// All common roots lie in the given set; these are they.
    Roots(Vec<BFE>),
}

/// Whether the common roots of `polys` all lie in `legal`, and which they are.
///
/// The common roots are the roots of `g = gcd(polys)`. They lie in `legal`
/// exactly if `g` divides `Z^deg(g)`, where `Z` is the polynomial whose roots
/// are the elements of `legal`, each once.
pub fn confine(polys: &[Poly], legal: &[BFE]) -> Confinement {
    let g = polys
        .iter()
        .cloned()
        .fold(Polynomial::new(vec![]), gcd);
    if is_zero_poly(&g) {
        return Confinement::Unconfined;
    }
    let legal_x = legal.iter().map(|b| b.lift()).collect::<Vec<XFE>>();
    let z = Polynomial::zerofier(&legal_x);
    let mut z_pow: Poly = Polynomial::new(vec![XFE::ONE]);
    for _ in 0..g.degree().max(0) {
        z_pow = z_pow * z.clone();
    }
    let (_, rem) = z_pow.divide(&g);
    if !is_zero_poly(&rem) {
        return Confinement::Escapes(g);
    }
    let roots = legal
        .iter()
        .copied()
        .filter(|&b| g.evaluate_in_same_field(b.lift()).is_zero())
        .collect();
    Confinement::Roots(roots)
}

// ---------------------------------------------------------------------------
// The honest trace

pub fn hash_main(col: HashMainColumn) -> usize {
    col.master_main_index()
}
pub fn hash_aux(col: HashAuxColumn) -> usize {
    col.master_aux_index()
}
pub fn proc_main(col: ProcessorMainColumn) -> usize {
    col.master_main_index()
}
pub fn proc_aux(col: ProcessorAuxColumn) -> usize {
    col.master_aux_index()
}

pub fn opcode(i: Instruction) -> BFE {
    i.opcode_b()
}

pub fn mode(m: HashTableMode) -> BFE {
    m.into()
}

pub const HASH_TABLE_INSTRUCTIONS: [Instruction; 4] = [
    Instruction::Hash,
    Instruction::SpongeInit,
    Instruction::SpongeAbsorb,
    Instruction::SpongeSqueeze,
];

/// The Processor Table and the Hash Table of one execution, in the
/// master-table layout of the AIR, padded to the same height. Columns of other
/// tables are 0.
pub struct Trace {
    pub main: Array2<BFE>,
    pub aux: Array2<XFE>,
    pub ch: Vec<XFE>,
    pub height: usize,
    pub hash_len: usize,
    pub proc_len: usize,
}

const STATE_0_TO_3_LIMBS: [[HashMainColumn; 4]; 4] = {
    use HashMainColumn::*;
    [
        [
            State0HighestLkIn,
            State0MidHighLkIn,
            State0MidLowLkIn,
            State0LowestLkIn,
        ],
        [
            State1HighestLkIn,
            State1MidHighLkIn,
            State1MidLowLkIn,
            State1LowestLkIn,
        ],
        [
            State2HighestLkIn,
            State2MidHighLkIn,
            State2MidLowLkIn,
            State2LowestLkIn,
        ],
        [
            State3HighestLkIn,
            State3MidHighLkIn,
            State3MidLowLkIn,
            State3LowestLkIn,
        ],
    ]
};

const STATE_4_TO_9: [HashMainColumn; 6] = {
    use HashMainColumn::*;
    [State4, State5, State6, State7, State8, State9]
};

pub const STACK_WEIGHTS: [ChallengeId; 10] = {
    use ChallengeId::*;
    [
        StackWeight0,
        StackWeight1,
        StackWeight2,
        StackWeight3,
        StackWeight4,
        StackWeight5,
        StackWeight6,
        StackWeight7,
        StackWeight8,
        StackWeight9,
    ]
};

const PROC_ST: [ProcessorMainColumn; 10] = {
    use ProcessorMainColumn::*;
    [ST0, ST1, ST2, ST3, ST4, ST5, ST6, ST7, ST8, ST9]
};
const PROC_HV: [ProcessorMainColumn; 5] = {
    use ProcessorMainColumn::*;
    [HV0, HV1, HV2, HV3, HV4]
};

/// `state_0` through `state_9` of a master row, as the AIR reads them: the
/// first four recomposed from their `lkin` limbs, Montgomery-corrected.
pub fn hash_rate(main: &Array2<BFE>, row: usize) -> [BFE; 10] {
    let inv = MONTGOMERY_MODULUS.inverse();
    let mut out = [bfe!(0); 10];
    for (i, limbs) in STATE_0_TO_3_LIMBS.iter().enumerate() {
        let [hi, mh, ml, lo] = limbs.map(|c| main[[row, hash_main(c)]]);
        out[i] = (hi * bfe!(1_u64 << 48) + mh * bfe!(1_u64 << 32) + ml * bfe!(1_u64 << 16) + lo)
            * inv;
    }
    for (i, c) in STATE_4_TO_9.iter().enumerate() {
        out[4 + i] = main[[row, hash_main(*c)]];
    }
    out
}

impl Trace {
    pub fn of(program: Program, non_determinism: NonDeterminism, seed: u64) -> Self {
        let (aet, _) = VM::trace_execution(program, PublicInput::default(), non_determinism)
            .expect("the audit program runs");
        Self::from_aet(&aet, challenges(seed))
    }

    pub fn from_aet(aet: &AlgebraicExecutionTrace, ch: Vec<XFE>) -> Self {
        let height = aet.padded_height();
        let mut main = Array2::<BFE>::zeros((height, NUM_MAIN));
        let aux = Array2::<XFE>::zeros((height, NUM_AUX));

        // Hash Table: as `HashTable::fill` and `HashTable::pad` in
        // `triton-vm/src/table/hash.rs`, and section “Padding” of
        // `hash-table.md`.
        let parts = [
            (&aet.program_hash_trace, HashTableMode::ProgramHashing),
            (&aet.sponge_trace, HashTableMode::Sponge),
            (&aet.hash_trace, HashTableMode::Hash),
        ];
        let mut row = 0;
        for (part, m) in parts {
            for local in part.rows() {
                for col in HashMainColumn::iter() {
                    main[[row, hash_main(col)]] = local[col.main_index()];
                }
                main[[row, hash_main(HashMainColumn::Mode)]] = mode(m);
                row += 1;
            }
        }
        let hash_len = row;
        let high_limbs_inv = bfe!((1_u64 << 32) - 1).inverse();
        let round_0_constants = HashTable::tip5_round_constants_by_round_number(0);
        for r in hash_len..height {
            for c in [
                HashMainColumn::State0Inv,
                HashMainColumn::State1Inv,
                HashMainColumn::State2Inv,
                HashMainColumn::State3Inv,
            ] {
                main[[r, hash_main(c)]] = high_limbs_inv;
            }
            for (i, &k) in round_0_constants.iter().enumerate() {
                main[[r, hash_main(HashTable::round_constant_column_by_index(i))]] = k;
            }
            main[[r, hash_main(HashMainColumn::Mode)]] = mode(HashTableMode::Pad);
            main[[r, hash_main(HashMainColumn::CI)]] = opcode(Instruction::Hash);
        }

        // Processor Table: as `ProcessorTable::fill` and `ProcessorTable::pad`.
        let proc_len = aet.processor_trace.nrows();
        for (r, local) in aet.processor_trace.rows().into_iter().enumerate() {
            for col in ProcessorMainColumn::iter() {
                main[[r, proc_main(col)]] = local[col.main_index()];
            }
        }
        for r in proc_len..height {
            for col in ProcessorMainColumn::iter() {
                main[[r, proc_main(col)]] = main[[proc_len - 1, proc_main(col)]];
            }
            main[[r, proc_main(ProcessorMainColumn::IsPadding)]] = bfe!(1);
            main[[
                r,
                proc_main(ProcessorMainColumn::ClockJumpDifferenceLookupMultiplicity),
            ]] = bfe!(0);
            main[[r, proc_main(ProcessorMainColumn::CLK)]] = bfe!(r as u64);
        }

        let mut trace = Self {
            main,
            aux,
            ch,
            height,
            hash_len,
            proc_len,
        };
        trace.fill_hash_aux();
        trace.fill_processor_aux();
        trace
    }

    fn c(&self, id: ChallengeId) -> XFE {
        self.ch[id.index()]
    }

    fn compress_rate(&self, rate: [BFE; 10]) -> XFE {
        STACK_WEIGHTS
            .iter()
            .zip(rate)
            .map(|(&w, a)| self.c(w) * a)
            .sum()
    }

    fn compress_digest(&self, digest: [BFE; 5]) -> XFE {
        STACK_WEIGHTS
            .iter()
            .zip(digest)
            .map(|(&w, d)| self.c(w) * d)
            .sum()
    }

    /// `HashInputCompression` and `HashLookupServerLogDerivative`, from
    /// section “Processor Table and Hash Table” of `table-linking.md`.
    fn fill_hash_aux(&mut self) {
        let ic = hash_aux(HashAuxColumn::HashInputCompression);
        let lambda = hash_aux(HashAuxColumn::HashLookupServerLogDerivative);
        let gamma = self.c(ChallengeId::HashLookupIndeterminate);
        let weight = self.c(ChallengeId::HashLookupInputWeight);
        let hash_mode = mode(HashTableMode::Hash);
        for r in 0..self.height {
            let round = self.main[[r, hash_main(HashMainColumn::RoundNumber)]];
            let m = self.main[[r, hash_main(HashMainColumn::Mode)]];
            let rate = hash_rate(&self.main, r);
            self.aux[[r, ic]] = if round.is_zero() && m == hash_mode {
                self.compress_rate(rate)
            } else if !round.is_zero() {
                self.aux[[r - 1, ic]]
            } else {
                XFE::ZERO
            };
            self.aux[[r, lambda]] = if r == 0 {
                XFE::ZERO
            } else if round == bfe!(5) && m == hash_mode {
                let mult = self.main[[r, hash_main(HashMainColumn::HashLookupMultiplicity)]];
                let digest = rate[..5].try_into().unwrap();
                let pair = weight * self.aux[[r, ic]] + self.compress_digest(digest);
                self.aux[[r - 1, lambda]] + (gamma - pair).inverse() * mult
            } else {
                self.aux[[r - 1, lambda]]
            };
        }
    }

    /// `HashLookupClientLogDerivative`, from the same section.
    fn fill_processor_aux(&mut self) {
        let lambda = proc_aux(ProcessorAuxColumn::HashLookupClientLogDerivative);
        let gamma = self.c(ChallengeId::HashLookupIndeterminate);
        let weight = self.c(ChallengeId::HashLookupInputWeight);
        self.aux[[0, lambda]] = XFE::ZERO;
        for r in 0..self.height - 1 {
            let ci = self.main[[r, proc_main(ProcessorMainColumn::CI)]];
            let st = PROC_ST.map(|c| self.main[[r, proc_main(c)]]);
            let hv = PROC_HV.map(|c| self.main[[r, proc_main(c)]]);
            let hv5 = self.main[[r, proc_main(ProcessorMainColumn::HV5)]];
            let input = if ci == opcode(Instruction::Hash) {
                Some(st)
            } else if ci == opcode(Instruction::MerkleStep)
                || ci == opcode(Instruction::MerkleStepMem)
            {
                // `hv5` is 1 if the digest on the stack is the right sibling.
                let (left, right) = if hv5.is_one() {
                    (hv, st[..5].try_into().unwrap())
                } else {
                    (st[..5].try_into().unwrap(), hv)
                };
                let left: [BFE; 5] = left;
                let right: [BFE; 5] = right;
                Some([left, right].concat().try_into().unwrap())
            } else {
                None
            };
            self.aux[[r + 1, lambda]] = match input {
                Some(a) => {
                    let digest = [0, 1, 2, 3, 4].map(|i| self.main[[r + 1, proc_main(PROC_ST[i])]]);
                    let pair = weight * self.compress_rate(a) + self.compress_digest(digest);
                    self.aux[[r, lambda]] + (gamma - pair).inverse()
                }
                None => self.aux[[r, lambda]],
            };
        }
    }

    /// Rows `r` and `r + 1`.
    pub fn pair(&self, r: usize) -> (Array2<BFE>, Array2<XFE>) {
        (
            self.main.slice(s![r..r + 2, ..]).to_owned(),
            self.aux.slice(s![r..r + 2, ..]).to_owned(),
        )
    }

    /// Row `r` alone.
    pub fn row(&self, r: usize) -> (Array2<BFE>, Array2<XFE>) {
        (
            self.main.slice(s![r..r + 1, ..]).to_owned(),
            self.aux.slice(s![r..r + 1, ..]).to_owned(),
        )
    }

    pub fn hash_mode(&self, r: usize) -> BFE {
        self.main[[r, hash_main(HashMainColumn::Mode)]]
    }
    pub fn hash_round(&self, r: usize) -> BFE {
        self.main[[r, hash_main(HashMainColumn::RoundNumber)]]
    }
    pub fn hash_ci(&self, r: usize) -> BFE {
        self.main[[r, hash_main(HashMainColumn::CI)]]
    }
    pub fn proc_ci(&self, r: usize) -> BFE {
        self.main[[r, proc_main(ProcessorMainColumn::CI)]]
    }
}

/// The audit program: `sponge_init`, `x_absorb_horner3`, `b_absorb_horner10`,
/// `sponge_absorb`, `sponge_squeeze`, `hash` (twice with the same input, once
/// with another), `merkle_step` and `merkle_step_mem`.
pub fn audit_program() -> (Program, NonDeterminism) {
    let push_digest = |d: Digest| {
        let [d0, d1, d2, d3, d4] = d.0;
        triton_asm!(push {d4} push {d3} push {d2} push {d1} push {d0})
    };
    let acc_digest = Digest::new(bfe_array![2, 12, 22, 32, 42]);
    let sibling = Digest::new(bfe_array![10, 11, 12, 13, 14]);
    let auth_path_address = 1337_u64;
    let program = triton_program! {
        sponge_init
        push 4 push 3 push 2 push 0 push 0 push 0
        divine 5 divine 5
        x_absorb_horner3 b_absorb_horner10
        sponge_absorb
        sponge_squeeze pop 5 pop 5
        pop 5 pop 1
        divine 5 divine 5
        hash pop 5
        push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0
        hash pop 5
        push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0 push 0
        hash pop 5
        push 3
        {&push_digest(acc_digest)}
        merkle_step
        pop 5 pop 1
        push {auth_path_address}
        push 0
        push 2
        {&push_digest(acc_digest)}
        merkle_step_mem
        pop 5 pop 3
        halt
    };
    let secret = (0..40_u64).map(|i| bfe!(i * i + 7)).collect::<Vec<_>>();
    let ram = (auth_path_address..)
        .map(BFieldElement::new)
        .zip(sibling.values())
        .collect::<std::collections::HashMap<_, _>>();
    let nd = NonDeterminism::new(secret)
        .with_digests(vec![sibling])
        .with_ram(ram);
    (program, nd)
}
