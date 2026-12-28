//! Mechanized audit of the four columns of the Lookup Argument between the
//! Processor Table and the Hash Table:
//!
//! - Processor `HashLookupClientLogDerivative` (auxiliary),
//! - Hash `HashLookupServerLogDerivative` (auxiliary),
//! - Hash `HashInputCompression` (auxiliary),
//! - Hash `HashLookupMultiplicity` (main).
//!
//! Constraint numbers in messages are 1-based positions in the vectors that
//! `triton-air` returns; for the Hash Table's transition constraints they
//! coincide with the numbered list of `hash-table.md`.

use std::sync::LazyLock;

use air::table::hash::HashTableMode;
use air::table_column::HashAuxColumn;
use air::table_column::HashMainColumn;
use air::table_column::ProcessorAuxColumn;
use air::table_column::ProcessorMainColumn;
use air_audit::*;
use constraint_circuit::DualRowIndicator;
use constraint_circuit::DualRowIndicator::*;
use constraint_circuit::SingleRowIndicator;
use ndarray::Array2;
use ndarray::concatenate;
use ndarray::Axis;
use triton_vm::isa::instruction::Instruction;
use triton_vm::prelude::*;

static TRACE: LazyLock<Trace> = LazyLock::new(|| {
    let (program, nd) = audit_program();
    Trace::of(program, nd, 0x5eed)
});

const P: u64 = BFieldElement::P;

fn b(x: u64) -> BFE {
    BFE::new(x)
}

/// Adversarial values for an auxiliary cell whose honest value is `honest`.
fn adversarial_aux(honest: XFE) -> Vec<XFE> {
    let mut v: Vec<XFE> = [0, 1, 2, P - 1, P - 2, (1 << 32) - 1, 1 << 63]
        .map(|x| b(x).lift())
        .to_vec();
    v.extend([
        honest + XFE::ONE,
        honest - XFE::ONE,
        -honest,
        honest + honest,
        pseudo_random_xfe(1),
        pseudo_random_xfe(2),
    ]);
    v.retain(|&x| x != honest);
    v.dedup();
    v
}

/// Adversarial values for a main cell whose honest value is `honest`.
fn adversarial_main(honest: BFE) -> Vec<BFE> {
    let mut v: Vec<BFE> = [0, 1, 2, 3, 5, 6, P - 1, P - 2, (1 << 32) - 1, 1 << 63]
        .map(b)
        .to_vec();
    v.extend([honest + b(1), honest - b(1), b(0x1234_5678_9abc_def0 % P)]);
    v.retain(|&x| x != honest);
    v.dedup();
    v
}

fn rounds_adv() -> Vec<BFE> {
    let mut v = (0..=8).map(b).collect::<Vec<_>>();
    v.extend([b(P - 1), b(P - 2), b(1 << 32), b(0x0fed_cba9_8765_4321)]);
    v
}
fn modes_adv() -> Vec<BFE> {
    let mut v = (0..=5).map(b).collect::<Vec<_>>();
    v.extend([b(P - 1), b(P - 2), b(1 << 32), b(0x0bad_cafe_0bad_cafe)]);
    v
}
fn hash_cis_adv() -> Vec<BFE> {
    let mut v = HASH_TABLE_INSTRUCTIONS.map(opcode).to_vec();
    v.extend([b(0), opcode(Instruction::Push(b(0))), b(P - 1)]);
    v
}

fn hash_ctrl_cells_dual() -> Vec<DualRowIndicator> {
    [HashMainColumn::Mode, HashMainColumn::CI, HashMainColumn::RoundNumber]
        .into_iter()
        .flat_map(|c| [CurrentMain(hash_main(c)), NextMain(hash_main(c))])
        .collect()
}
fn hash_ctrl_cells_single() -> Vec<SingleRowIndicator> {
    [HashMainColumn::Mode, HashMainColumn::CI, HashMainColumn::RoundNumber]
        .into_iter()
        .map(|c| SingleRowIndicator::Main(hash_main(c)))
        .collect()
}

fn split(m: &Array2<BFE>, a: &Array2<XFE>, row: usize) -> (Array2<BFE>, Array2<XFE>) {
    (
        m.slice(ndarray::s![row..row + 1, ..]).to_owned(),
        a.slice(ndarray::s![row..row + 1, ..]).to_owned(),
    )
}

fn join(m0: &Array2<BFE>, m1: &Array2<BFE>, a0: &Array2<XFE>, a1: &Array2<XFE>) -> (Array2<BFE>, Array2<XFE>) {
    (
        concatenate(Axis(0), &[m0.view(), m1.view()]).unwrap(),
        concatenate(Axis(0), &[a0.view(), a1.view()]).unwrap(),
    )
}

fn plus_one(v: &[usize]) -> Vec<usize> {
    v.iter().map(|i| i + 1).collect()
}

// ---------------------------------------------------------------------------
// The audited cells and the constraints that read them

struct AuxColumnUnderAudit<'a> {
    name: &'static str,
    col: usize,
    initial: Vec<(usize, &'a Single)>,
    transition: Vec<(usize, &'a Dual)>,
    terminal: Vec<(usize, &'a Single)>,
}

impl<'a> AuxColumnUnderAudit<'a> {
    fn new(
        name: &'static str,
        col: usize,
        own: &'a Constraints,
        cross_terminal: &'a [Single],
    ) -> Self {
        let single = [SingleRowIndicator::Aux(col)];
        let dual = [CurrentAux(col), NextAux(col)];
        let mut terminal = reading(&own.terminal, &single);
        // cross-table terminal constraints, numbered after the table's own
        let offset = own.terminal.len();
        terminal.extend(
            reading(cross_terminal, &single)
                .into_iter()
                .map(|(i, c)| (offset + i, c)),
        );
        Self {
            name,
            col,
            initial: reading(&own.initial, &single),
            transition: reading(&own.transition, &dual),
            terminal,
        }
    }

    /// The constraints reading the column that reject the trace when the
    /// column holds `v` in row `r` and its honest value everywhere else.
    fn rejections(&self, t: &Trace, r: usize, v: XFE) -> Vec<String> {
        let mut out = vec![];
        if r == 0 {
            let (m, mut a) = t.row(0);
            a[[0, self.col]] = v;
            for i in violated(&self.initial, &m, &a, &t.ch) {
                out.push(format!("initial {}", i + 1));
            }
        }
        if r > 0 {
            let (m, mut a) = t.pair(r - 1);
            a[[1, self.col]] = v;
            for i in violated(&self.transition, &m, &a, &t.ch) {
                out.push(format!("transition {} on ({}, {})", i + 1, r - 1, r));
            }
        }
        if r + 1 < t.height {
            let (m, mut a) = t.pair(r);
            a[[0, self.col]] = v;
            for i in violated(&self.transition, &m, &a, &t.ch) {
                out.push(format!("transition {} on ({}, {})", i + 1, r, r + 1));
            }
        }
        if r + 1 == t.height {
            let (m, mut a) = t.row(r);
            a[[0, self.col]] = v;
            for i in violated(&self.terminal, &m, &a, &t.ch) {
                out.push(format!("terminal {}", i + 1));
            }
        }
        out
    }

    fn assert_honest_baseline(&self, t: &Trace) {
        assert!(!self.transition.is_empty(), "{}: no transition constraint reads it", self.name);
        let (m, a) = t.row(0);
        let v = violated(&self.initial, &m, &a, &t.ch);
        assert!(v.is_empty(), "{}: honest row 0 violates initial {:?}", self.name, plus_one(&v));
        for r in 0..t.height - 1 {
            let (m, a) = t.pair(r);
            let v = violated(&self.transition, &m, &a, &t.ch);
            assert!(
                v.is_empty(),
                "{}: honest pair ({r}, {}) violates transition {:?}",
                self.name,
                r + 1,
                plus_one(&v)
            );
        }
        let (m, a) = t.row(t.height - 1);
        let v = violated(&self.terminal, &m, &a, &t.ch);
        assert!(v.is_empty(), "{}: honest last row violates terminal {:?}", self.name, plus_one(&v));
    }

    /// Vary the column in one row at a time, at adversarial values; compare
    /// the rows where this is rejected with `expected_rejected`.
    fn assert_single_row_variations(&self, t: &Trace, expected_rejected: impl Fn(usize) -> bool) {
        let mut failures = vec![];
        let mut num_cases = 0;
        for r in 0..t.height {
            let honest = t.aux[[r, self.col]];
            for v in adversarial_aux(honest) {
                num_cases += 1;
                let rejected = !self.rejections(t, r, v).is_empty();
                if rejected != expected_rejected(r) {
                    failures.push(format!(
                        "row {r} (Hash mode {}, round_no {}, CI {}; Processor CI {}), value {v}: \
                         rejected = {rejected}, expected {}",
                        t.hash_mode(r),
                        t.hash_round(r),
                        t.hash_ci(r),
                        t.proc_ci(r),
                        expected_rejected(r)
                    ));
                }
            }
        }
        eprintln!("{}: {num_cases} single-row variations checked", self.name);
        assert!(
            failures.is_empty(),
            "{}: {} of {num_cases} variations misbehave, first ones:\n{}",
            self.name,
            failures.len(),
            failures.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

// ---------------------------------------------------------------------------
// Test 1: each auxiliary column is pinned in every row of a real trace

#[test]
fn honest_trace_has_every_kind_of_row() {
    let t = &*TRACE;
    let hash_rows = (0..t.height)
        .map(|r| (t.hash_mode(r), t.hash_round(r), t.hash_ci(r)))
        .collect::<std::collections::HashSet<_>>();
    for (m, ci) in [
        (HashTableMode::ProgramHashing, Instruction::Hash),
        (HashTableMode::Sponge, Instruction::SpongeInit),
        (HashTableMode::Sponge, Instruction::SpongeAbsorb),
        (HashTableMode::Sponge, Instruction::SpongeSqueeze),
        (HashTableMode::Hash, Instruction::Hash),
        (HashTableMode::Pad, Instruction::Hash),
    ] {
        assert!(
            hash_rows.iter().any(|&(mm, _, cc)| mm == mode(m) && cc == opcode(ci)),
            "no Hash row with mode {m} and CI {ci}"
        );
    }
    let proc_cis = (0..t.height).map(|r| t.proc_ci(r)).collect::<Vec<_>>();
    for i in [
        Instruction::Hash,
        Instruction::MerkleStep,
        Instruction::MerkleStepMem,
        Instruction::SpongeInit,
        Instruction::SpongeAbsorb,
        Instruction::SpongeSqueeze,
        Instruction::XAbsorbHorner3,
        Instruction::BAbsorbHorner10,
    ] {
        assert!(proc_cis.contains(&opcode(i)), "program does not execute {i}");
    }
    assert!(t.proc_len < t.height, "Processor Table has no padding rows");
    assert!(t.hash_len < t.height, "Hash Table has no padding rows");
    // `hash` of the zero input runs twice: one permutation with multiplicity 2
    let mults = (0..t.hash_len)
        .map(|r| t.main[[r, hash_main(HashMainColumn::HashLookupMultiplicity)]])
        .collect::<Vec<_>>();
    assert!(mults.contains(&b(2)), "no Hash Table pair with multiplicity 2");
    eprintln!(
        "height {}, Processor rows {}, Hash rows {}",
        t.height, t.proc_len, t.hash_len
    );
}

#[test]
fn hash_lookup_terminal_holds_on_the_honest_trace() {
    let t = &*TRACE;
    let last = t.height - 1;
    let client = t.aux[[last, proc_aux(ProcessorAuxColumn::HashLookupClientLogDerivative)]];
    let server = t.aux[[last, hash_aux(HashAuxColumn::HashLookupServerLogDerivative)]];
    assert!(!client.is_zero());
    assert_eq!(client, server);
}

#[test]
fn client_log_derivative_is_pinned_in_every_row() {
    let t = &*TRACE;
    let own = processor_constraints();
    let cross = cross_table_terminal_constraints();
    let col = AuxColumnUnderAudit::new(
        "HashLookupClientLogDerivative",
        proc_aux(ProcessorAuxColumn::HashLookupClientLogDerivative),
        &own,
        &cross,
    );
    assert_eq!(col.initial.len(), 1);
    assert_eq!(col.transition.len(), 1);
    assert_eq!(col.terminal.len(), 1);
    col.assert_honest_baseline(t);
    col.assert_single_row_variations(t, |_| true);
}

#[test]
fn server_log_derivative_is_pinned_in_every_row() {
    let t = &*TRACE;
    let own = hash_constraints();
    let cross = cross_table_terminal_constraints();
    let col = AuxColumnUnderAudit::new(
        "HashLookupServerLogDerivative",
        hash_aux(HashAuxColumn::HashLookupServerLogDerivative),
        &own,
        &cross,
    );
    assert_eq!(col.initial.len(), 1);
    assert_eq!(col.transition.len(), 1);
    assert_eq!(col.terminal.len(), 1);
    col.assert_honest_baseline(t);
    col.assert_single_row_variations(t, |_| true);
}

/// `HashInputCompression` is pinned in every row of a permutation in mode
/// `hash` (the claim of `hash-table.md`). Elsewhere, a run of rows from a row
/// with `round_no` 0 up to the row before the next row with `round_no` 0 is
/// carried as a block; a single row is free exactly if it is such a run by
/// itself (`round_no` 0, mode not `hash`, next row `round_no` 0 or none).
#[test]
fn input_compression_is_pinned_exactly_where_claimed() {
    let t = &*TRACE;
    let own = hash_constraints();
    let cross = cross_table_terminal_constraints();
    let col = AuxColumnUnderAudit::new(
        "HashInputCompression",
        hash_aux(HashAuxColumn::HashInputCompression),
        &own,
        &cross,
    );
    assert_eq!(col.initial.len(), 0, "the spec lists no initial constraint");
    assert_eq!(col.transition.len(), 2, "IC update (14) and Λ update (15)");
    col.assert_honest_baseline(t);
    let hash = mode(HashTableMode::Hash);
    col.assert_single_row_variations(t, |r| {
        let free = t.hash_round(r).is_zero()
            && t.hash_mode(r) != hash
            && (r + 1 == t.height || t.hash_round(r + 1).is_zero());
        !free
    });

    // Whole runs: varying every row of a run by the same offset is rejected
    // exactly if the run belongs to a permutation in mode `hash`.
    let ic = col.col;
    let mut starts = (0..t.height).filter(|&r| t.hash_round(r).is_zero()).collect::<Vec<_>>();
    starts.push(t.height);
    let mut checked = 0;
    for w in starts.windows(2) {
        let (start, end) = (w[0], w[1]);
        let delta = pseudo_random_xfe(start as u64 + 77);
        let rejected = (start.saturating_sub(1)..end.min(t.height - 1)).any(|r| {
            let (m, mut a) = t.pair(r);
            if (start..end).contains(&r) {
                a[[0, ic]] += delta;
            }
            if (start..end).contains(&(r + 1)) {
                a[[1, ic]] += delta;
            }
            !violated(&col.transition, &m, &a, &t.ch).is_empty()
        });
        assert_eq!(
            rejected,
            t.hash_mode(start) == hash,
            "run {start}..{end} (mode {}): rejected = {rejected}",
            t.hash_mode(start)
        );
        checked += 1;
    }
    eprintln!("HashInputCompression: {checked} runs checked");
}

// ---------------------------------------------------------------------------
// Test 1, symbolic: the coefficient of the next value vanishes only at guard
// values that the guard constraints exclude

/// For an accumulator constraint `c`, linear in `cell`, the coefficient of
/// `cell`. Asserts linearity on three points.
fn coefficient(c: &Dual, m: &Array2<BFE>, a: &Array2<XFE>, ch: &[XFE], cell: Cell) -> XFE {
    let at = |k: XFE| {
        let mut a = a.clone();
        a[[cell.row, cell.col]] += k;
        eval(c, m, &a, ch)
    };
    let (c0, c1, c2) = (at(XFE::ZERO), at(XFE::ONE), at(XFE::ONE + XFE::ONE));
    assert_eq!(c2 - c1, c1 - c0, "constraint is not linear in the audited cell");
    c1 - c0
}

struct HashGuards<'a> {
    trans: Vec<(usize, &'a Dual)>,
    cons: Vec<(usize, &'a Single)>,
}

impl<'a> HashGuards<'a> {
    fn new(cs: &'a Constraints) -> Self {
        Self {
            trans: supported_in(&cs.transition, &hash_ctrl_cells_dual()),
            cons: supported_in(&cs.consistency, &hash_ctrl_cells_single()),
        }
    }

    /// The guard constraints that the window violates.
    fn violated(&self, m: &Array2<BFE>, a: &Array2<XFE>, ch: &[XFE]) -> Vec<String> {
        let mut out = violated(&self.trans, m, a, ch)
            .into_iter()
            .map(|i| format!("transition {}", i + 1))
            .collect::<Vec<_>>();
        for row in 0..m.nrows() {
            let (mr, ar) = split(m, a, row);
            out.extend(
                violated(&self.cons, &mr, &ar, ch)
                    .into_iter()
                    .map(|i| format!("consistency {} on row {row}", i + 1)),
            );
        }
        out
    }

    fn current_row_is_legal(&self, m: &Array2<BFE>, a: &Array2<XFE>, ch: &[XFE]) -> bool {
        let (mr, ar) = split(m, a, 0);
        violated(&self.cons, &mr, &ar, ch).is_empty()
    }
}

fn set_hash_guards(m: &mut Array2<BFE>, row: usize, md: BFE, ci: BFE, rn: BFE) {
    m[[row, hash_main(HashMainColumn::Mode)]] = md;
    m[[row, hash_main(HashMainColumn::CI)]] = ci;
    m[[row, hash_main(HashMainColumn::RoundNumber)]] = rn;
}

/// Representative honest Hash Table pairs: the first of each kind of
/// (mode, CI, round_no) → (mode', CI', round_no').
fn representative_hash_pairs(t: &Trace) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    (0..t.height - 1)
        .filter(|&r| {
            seen.insert((
                t.hash_mode(r),
                t.hash_ci(r),
                t.hash_round(r),
                t.hash_mode(r + 1),
                t.hash_ci(r + 1),
                t.hash_round(r + 1),
            ))
        })
        .collect()
}

/// Search, over current guards in their legal sets (proven by the
/// confinement tests below) and next guards at adversarial values, for an
/// assignment that satisfies every guard constraint and makes the
/// coefficient of `cell` vanish. Returns those not allowed by `allowed`.
fn hash_coefficient_search(
    target: &Dual,
    cell: Cell,
    allowed: impl Fn(BFE, BFE) -> bool,
) -> (usize, Vec<String>) {
    let t = &*TRACE;
    let cs = hash_constraints();
    let guards = HashGuards::new(&cs);
    let mut found = vec![];
    let mut num_legal = 0;
    for base in representative_hash_pairs(t) {
        let (m0, a) = t.pair(base);
        for md in 0..=3 {
            for ci in HASH_TABLE_INSTRUCTIONS.map(opcode) {
                for rn in 0..=5 {
                    let mut m = m0.clone();
                    set_hash_guards(&mut m, 0, b(md), ci, b(rn));
                    if !guards.current_row_is_legal(&m, &a, &t.ch) {
                        continue;
                    }
                    for md_n in modes_adv() {
                        for ci_n in hash_cis_adv() {
                            for rn_n in rounds_adv() {
                                set_hash_guards(&mut m, 1, md_n, ci_n, rn_n);
                                if !guards.violated(&m, &a, &t.ch).is_empty() {
                                    continue;
                                }
                                num_legal += 1;
                                let k = coefficient(target, &m, &a, &t.ch, cell);
                                if k.is_zero() && !allowed(rn_n, md_n) {
                                    found.push(format!(
                                        "base pair {base}: (mode {md}, CI {ci}, round_no {rn}) → \
                                         (mode {md_n}, CI {ci_n}, round_no {rn_n})"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (num_legal, found)
}

fn the_transition_reading(cs: &Constraints, cell: DualRowIndicator, also_reading: Option<DualRowIndicator>) -> usize {
    let hits = reading(&cs.transition, &[cell])
        .into_iter()
        .filter(|(_, c)| also_reading.is_none_or(|o| support(c).contains(&o)))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(hits.len(), 1, "expected one transition constraint reading {cell}");
    hits[0]
}

#[test]
fn server_log_derivative_coefficient_vanishes_only_at_illegal_guards() {
    let cs = hash_constraints();
    let lambda = hash_aux(HashAuxColumn::HashLookupServerLogDerivative);
    let idx = the_transition_reading(&cs, NextAux(lambda), None);
    for (cell, what) in [(Cell::aux(1, lambda), "Λ'"), (Cell::aux(0, lambda), "Λ")] {
        let (n, found) = hash_coefficient_search(&cs.transition[idx], cell, |_, _| false);
        eprintln!("server {what}: {n} guard-legal assignments, {} with zero coefficient", found.len());
        assert!(n > 0);
        assert!(
            found.is_empty(),
            "coefficient of {what} in transition {} vanishes at guard-legal assignments:\n{}",
            idx + 1,
            found.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

#[test]
fn input_compression_coefficient_vanishes_only_where_it_is_not_consumed() {
    let cs = hash_constraints();
    let ic = hash_aux(HashAuxColumn::HashInputCompression);
    let lambda = hash_aux(HashAuxColumn::HashLookupServerLogDerivative);
    // the IC constraint: reads IC' but not Λ'
    let idx = reading(&cs.transition, &[NextAux(ic)])
        .into_iter()
        .filter(|(_, c)| !support(c).contains(&NextAux(lambda)))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(idx.len(), 1);
    let idx = idx[0];
    let hash = mode(HashTableMode::Hash);
    // IC' may be free only in a row that starts a run outside mode `hash`.
    let (n, found) = hash_coefficient_search(&cs.transition[idx], Cell::aux(1, ic), |rn, md| {
        rn.is_zero() && md != hash
    });
    eprintln!("IC': {n} guard-legal assignments");
    assert!(found.is_empty(), "IC' unpinned at:\n{}", found.join("\n"));
    // IC may be dropped only before a row that starts a new run.
    let (_, found) =
        hash_coefficient_search(&cs.transition[idx], Cell::aux(0, ic), |rn, _| rn.is_zero());
    assert!(found.is_empty(), "IC not carried at:\n{}", found.join("\n"));
}

/// The client's coefficient is `sel(CI) + desel_hash(IB) · (🫖 − pair) +
/// desel_merkle(IB) · (🫖 − pair')`. Guards: `CI` and `IB0` through `IB6`,
/// at adversarial values; legal is what the Processor's consistency
/// constraints on these cells accept.
#[test]
fn client_log_derivative_coefficient_vanishes_only_at_illegal_guards() {
    let t = &*TRACE;
    let cs = processor_constraints();
    let lambda = proc_aux(ProcessorAuxColumn::HashLookupClientLogDerivative);
    let idx = the_transition_reading(&cs, NextAux(lambda), None);
    let ib_cols = {
        use ProcessorMainColumn::*;
        [IB0, IB1, IB2, IB3, IB4, IB5, IB6].map(proc_main)
    };
    let ci_col = proc_main(ProcessorMainColumn::CI);
    let mut ctrl_cells = ib_cols.map(SingleRowIndicator::Main).to_vec();
    ctrl_cells.push(SingleRowIndicator::Main(ci_col));
    let guard_cons = supported_in(&cs.consistency, &ctrl_cells);
    eprintln!(
        "Processor guard constraints on CI, IB0..6: consistency {:?}",
        plus_one(&guard_cons.iter().map(|(i, _)| *i).collect::<Vec<_>>())
    );
    let mut dual_ctrl = ib_cols.map(CurrentMain).to_vec();
    dual_ctrl.push(CurrentMain(ci_col));
    let guard_trans = supported_in(&cs.transition, &dual_ctrl);
    eprintln!(
        "Processor guard constraints on current CI, IB0..6: transition {:?}",
        plus_one(&guard_trans.iter().map(|(i, _)| *i).collect::<Vec<_>>())
    );

    let mut bases = vec![0, t.proc_len - 1, t.proc_len, t.height - 2];
    for i in [
        Instruction::Hash,
        Instruction::MerkleStep,
        Instruction::MerkleStepMem,
        Instruction::SpongeInit,
        Instruction::XAbsorbHorner3,
        Instruction::BAbsorbHorner10,
    ] {
        bases.push((0..t.proc_len).find(|&r| t.proc_ci(r) == opcode(i)).unwrap());
    }
    let ib_values = [b(0), b(1), b(2), b(P - 1)];
    let mut num_legal = 0;
    let mut found = vec![];
    for base in bases {
        let (m0, a) = t.pair(base);
        for code in 0..ib_values.len().pow(7) {
            let mut m = m0.clone();
            let mut composed = b(0);
            let mut c = code;
            for (k, &col) in ib_cols.iter().enumerate() {
                let v = ib_values[c % ib_values.len()];
                c /= ib_values.len();
                m[[0, col]] = v;
                composed += v * b(1 << k);
            }
            for ci in [composed, opcode(Instruction::Hash), opcode(Instruction::MerkleStep), b(P - 1)] {
                m[[0, ci_col]] = ci;
                let (mr, ar) = split(&m, &a, 0);
                if !violated(&guard_cons, &mr, &ar, &t.ch).is_empty()
                    || !violated(&guard_trans, &m, &a, &t.ch).is_empty()
                {
                    continue;
                }
                num_legal += 1;
                for cell in [Cell::aux(1, lambda), Cell::aux(0, lambda)] {
                    if coefficient(&cs.transition[idx], &m, &a, &t.ch, cell).is_zero() {
                        found.push(format!("base {base}: CI {ci}, IB code {code}, cell row {}", cell.row));
                    }
                }
            }
        }
    }
    eprintln!("client: {num_legal} guard-legal assignments");
    assert!(num_legal > 0);
    assert!(found.is_empty(), "client Λ unpinned at:\n{}", found.join("\n"));
}

// ---------------------------------------------------------------------------
// Test 2: the guards the lookup relies on are confined to their legal sets

/// `Mode` lies in {0, 1, 2, 3} on every row: the common roots in `Mode` of the
/// Hash Table's consistency constraints on (Mode, CI, round_no), for every
/// adversarial CI and round_no.
#[test]
fn hash_mode_is_confined_on_every_row() {
    let t = &*TRACE;
    let cs = hash_constraints();
    let guards = HashGuards::new(&cs);
    let (m0, a) = t.row(0);
    for ci in hash_cis_adv() {
        for rn in rounds_adv() {
            let mut m = m0.clone();
            set_hash_guards(&mut m, 0, b(0), ci, rn);
            let cell = Cell::main(0, hash_main(HashMainColumn::Mode));
            let polys = guards
                .cons
                .iter()
                .map(|(_, c)| univariate(c, &m, &a, &t.ch, cell))
                .collect::<Vec<_>>();
            let res = confine(&polys, &[0, 1, 2, 3].map(b));
            assert!(
                matches!(res, Confinement::Roots(_)),
                "Mode not confined for CI {ci}, round_no {rn}: {res:?}"
            );
        }
    }
}

/// `CI` is the opcode of `hash` in modes `program_hashing`, `hash`, `pad`, and
/// a Sponge instruction in mode `sponge`, for every adversarial round_no.
#[test]
fn hash_ci_is_confined_given_mode() {
    let t = &*TRACE;
    let cs = hash_constraints();
    let guards = HashGuards::new(&cs);
    let (m0, a) = t.row(0);
    for md in [
        HashTableMode::Pad,
        HashTableMode::ProgramHashing,
        HashTableMode::Sponge,
        HashTableMode::Hash,
    ] {
        let legal = if md == HashTableMode::Sponge {
            [Instruction::SpongeInit, Instruction::SpongeAbsorb, Instruction::SpongeSqueeze]
                .map(opcode)
                .to_vec()
        } else {
            vec![opcode(Instruction::Hash)]
        };
        for rn in rounds_adv() {
            let mut m = m0.clone();
            set_hash_guards(&mut m, 0, mode(md), b(0), rn);
            let cell = Cell::main(0, hash_main(HashMainColumn::CI));
            let polys = guards
                .cons
                .iter()
                .map(|(_, c)| univariate(c, &m, &a, &t.ch, cell))
                .collect::<Vec<_>>();
            let res = confine(&polys, &legal);
            assert!(
                matches!(res, Confinement::Roots(_)),
                "CI not confined in mode {md}, round_no {rn}: {res:?}"
            );
        }
    }
}

/// `round_no` lies in {0, …, 5} on every row, by induction: in the first row
/// by the initial constraints, and in the next row of every pair whose
/// current row is legal, for every legal mode' and CI'.
#[test]
fn hash_round_number_is_confined_on_every_row() {
    let t = &*TRACE;
    let cs = hash_constraints();
    let guards = HashGuards::new(&cs);
    let legal_rounds = (0..=5).map(b).collect::<Vec<_>>();
    let rn_col = hash_main(HashMainColumn::RoundNumber);

    // base case
    let init = supported_in(&cs.initial, &hash_ctrl_cells_single());
    let (m0, a0) = t.row(0);
    for md in 0..=3 {
        for ci in HASH_TABLE_INSTRUCTIONS.map(opcode) {
            let mut m = m0.clone();
            set_hash_guards(&mut m, 0, b(md), ci, b(0));
            let polys = init
                .iter()
                .chain(&guards.cons)
                .map(|(_, c)| univariate(c, &m, &a0, &t.ch, Cell::main(0, rn_col)))
                .collect::<Vec<_>>();
            let res = confine(&polys, &legal_rounds);
            assert!(
                matches!(res, Confinement::Roots(_)),
                "first row: round_no not confined for mode {md}, CI {ci}: {res:?}"
            );
        }
    }

    // induction step
    let (m0, a) = t.pair(0);
    let mut failures = vec![];
    let mut num_steps = 0;
    for md in 0..=3 {
        for ci in HASH_TABLE_INSTRUCTIONS.map(opcode) {
            for rn in 0..=5 {
                let mut m = m0.clone();
                set_hash_guards(&mut m, 0, b(md), ci, b(rn));
                if !guards.current_row_is_legal(&m, &a, &t.ch) {
                    continue;
                }
                for md_n in 0..=3 {
                    for ci_n in HASH_TABLE_INSTRUCTIONS.map(opcode) {
                        set_hash_guards(&mut m, 1, b(md_n), ci_n, b(0));
                        let (m1, a1) = split(&m, &a, 1);
                        let mut polys = guards
                            .trans
                            .iter()
                            .map(|(_, c)| univariate(c, &m, &a, &t.ch, Cell::main(1, rn_col)))
                            .collect::<Vec<_>>();
                        polys.extend(
                            guards
                                .cons
                                .iter()
                                .map(|(_, c)| univariate(c, &m1, &a1, &t.ch, Cell::main(0, rn_col))),
                        );
                        num_steps += 1;
                        let res = confine(&polys, &legal_rounds);
                        if !matches!(res, Confinement::Roots(_)) {
                            failures.push(format!(
                                "(mode {md}, CI {ci}, round_no {rn}) → (mode {md_n}, CI {ci_n}): \
                                 round_no' {res:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    eprintln!("round_no: {num_steps} induction steps checked");
    assert!(
        failures.is_empty(),
        "round_no' escapes {{0, …, 5}} after:\n{}",
        failures.join("\n")
    );
}

/// The spec claims nothing about the values of `HashLookupMultiplicity`
/// (`hash-table.md`, section “Main Columns”: no constraint reads it outside
/// the last row of a permutation in mode `hash`; `table-linking.md`: the
/// argument does not need it to count). This test checks that claim: the only
/// constraint reading it is the server's update, it reads it in the next row
/// only, and its coefficient there is non-zero exactly if
/// (round_no', mode') = (5, hash) over the legal guard set.
#[test]
fn hash_lookup_multiplicity_is_read_only_by_the_server_update() {
    let t = &*TRACE;
    let hash = hash_constraints();
    let proc = processor_constraints();
    let cross = cross_table_terminal_constraints();
    let col = hash_main(HashMainColumn::HashLookupMultiplicity);
    let single = [SingleRowIndicator::Main(col)];
    for (what, cs) in [
        ("hash initial", &hash.initial),
        ("hash consistency", &hash.consistency),
        ("hash terminal", &hash.terminal),
        ("processor initial", &proc.initial),
        ("processor consistency", &proc.consistency),
        ("processor terminal", &proc.terminal),
        ("cross-table terminal", &cross),
    ] {
        assert!(reading(cs, &single).is_empty(), "{what} reads the multiplicity");
    }
    assert!(reading(&proc.transition, &[CurrentMain(col), NextMain(col)]).is_empty());
    assert!(reading(&hash.transition, &[CurrentMain(col)]).is_empty());
    let lambda = hash_aux(HashAuxColumn::HashLookupServerLogDerivative);
    let idx = the_transition_reading(&hash, NextMain(col), None);
    assert!(support(&hash.transition[idx]).contains(&NextAux(lambda)));
    let c = &hash.transition[idx];

    let coeff_m = |m: &Array2<BFE>, a: &Array2<XFE>| {
        let mut m1 = m.clone();
        m1[[1, col]] += b(1);
        eval(c, &m1, a, &t.ch) - eval(c, m, a, &t.ch)
    };
    let (m0, a) = t.pair(0);
    for rn in 0..=5 {
        for md in 0..=3 {
            let mut m = m0.clone();
            m[[1, hash_main(HashMainColumn::RoundNumber)]] = b(rn);
            m[[1, hash_main(HashMainColumn::Mode)]] = b(md);
            let reads = !coeff_m(&m, &a).is_zero();
            assert_eq!(
                reads,
                rn == 5 && b(md) == mode(HashTableMode::Hash),
                "round_no' {rn}, mode' {md}"
            );
        }
    }
    // on the honest trace, at adversarial values
    for r in 0..t.height - 1 {
        let (m, a) = t.pair(r);
        let accumulates = t.hash_round(r + 1) == b(5) && t.hash_mode(r + 1) == mode(HashTableMode::Hash);
        for v in adversarial_main(m[[1, col]]) {
            let mut m1 = m.clone();
            m1[[1, col]] = v;
            assert_eq!(
                !eval(c, &m1, &a, &t.ch).is_zero(),
                accumulates,
                "pair ({r}, {}), multiplicity {v}",
                r + 1
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Test 3: the forgery of `table-linking.md` that transition constraint 3
// prevents

/// `table-linking.md`, section “The Accumulated Pairs”: without transition
/// constraint 3, a row with mode `sponge`, CI `sponge_init`, round_no 0 and
/// `HashInputCompression` s(a) could precede a row with mode `hash` and
/// round_no 5, which then accumulates (a, D₀) for any a.
///
/// The pair is built from two honest rows: a `sponge_init` row, and the last
/// row of a permutation in mode `hash`, with `HashInputCompression` set to the
/// compression of an input `a` that is not that permutation's, and
/// `HashLookupServerLogDerivative` updated accordingly. The accumulator
/// constraints (14, 15) accept it; the test asserts that some guard
/// constraint rejects it and names which.
#[test]
fn sponge_init_row_cannot_precede_round_5_hash_row() {
    let t = &*TRACE;
    let cs = hash_constraints();
    let guards = HashGuards::new(&cs);
    let sponge_init = (0..t.hash_len)
        .find(|&r| t.hash_ci(r) == opcode(Instruction::SpongeInit))
        .unwrap();
    let last_of_hash = (0..t.hash_len)
        .find(|&r| t.hash_mode(r) == mode(HashTableMode::Hash) && t.hash_round(r) == b(5))
        .unwrap();
    let (mc, mut ac) = t.row(sponge_init);
    let (mn, mut an) = t.row(last_of_hash);

    let ic = hash_aux(HashAuxColumn::HashInputCompression);
    let lambda = hash_aux(HashAuxColumn::HashLookupServerLogDerivative);
    let ch = |id: air::challenge_id::ChallengeId| t.ch[id.index()];
    let forged_input = (1..=10).map(|i| b(1000 + i)).collect::<Vec<_>>();
    let s_a: XFE = STACK_WEIGHTS
        .iter()
        .zip(&forged_input)
        .map(|(&w, &x)| ch(w) * x)
        .sum();
    ac[[0, ic]] = s_a;
    an[[0, ic]] = s_a;
    let digest = hash_rate(&mn, 0);
    let dc: XFE = STACK_WEIGHTS[..5]
        .iter()
        .zip(&digest[..5])
        .map(|(&w, &x)| ch(w) * x)
        .sum();
    let mult = mn[[0, hash_main(HashMainColumn::HashLookupMultiplicity)]];
    let gamma = ch(air::challenge_id::ChallengeId::HashLookupIndeterminate);
    let weight = ch(air::challenge_id::ChallengeId::HashLookupInputWeight);
    an[[0, lambda]] = ac[[0, lambda]] + (gamma - weight * s_a - dc).inverse() * mult;
    let (m, a) = join(&mc, &mn, &ac, &an);

    let accumulators = reading(&cs.transition, &[NextAux(ic), NextAux(lambda)]);
    let acc_violated = violated(&accumulators, &m, &a, &t.ch);
    assert!(
        acc_violated.is_empty(),
        "accumulator constraints {:?} reject the forged pair",
        plus_one(&acc_violated)
    );
    let rejected_by = guards.violated(&m, &a, &t.ch);
    eprintln!(
        "forged pair (rows {sponge_init} → {last_of_hash}) rejected by: {rejected_by:?}"
    );
    assert!(
        !rejected_by.is_empty(),
        "no guard constraint rejects a sponge_init row followed by a round_no 5 row in mode hash"
    );
}
