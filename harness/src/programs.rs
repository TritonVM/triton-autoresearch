//! The programs that the harness proves, and their witnesses: the base
//! program, the single verifier and the two-to-one verifier of
//! `AUTORESEARCH.md`, section *Metrics*.
//!
//! The module follows neptune-core's `proof_abstractions`. A program is a
//! type that implements [`TritonProgram`]: it returns its code together with
//! the [`Library`] of tasm-lib snippets that the code calls. A witness is a
//! type that implements [`SecretWitness`]: it holds everything the program
//! reads, and returns the claim and the nondeterminism with which the program
//! is run and proved. A [`ProverJob`](crate::prover::ProverJob) is built from a
//! witness and handed to the prover process.
//!
//! # The verifiers
//!
//! The single verifier [`SingleVerifier`] and the two-to-one verifier
//! [`TwoToOneVerifier`] follow the test `verify_two_proofs` of
//! `tasm-lib:tasm-lib/src/verifier/stark_verify.rs`, which section *Metrics*
//! names as the template. The witness, [`SingleVerifierWitness`] or
//! [`TwoToOneVerifierWitness`], is encoded into memory at tasm-lib's
//! `FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS`. The program finds
//! each claim and each proof inside it with tasm-lib's macro `field!`, and
//! runs `StarkVerify` on each pair, then halts. If a proof is invalid,
//! `StarkVerify` crashes the VM, so the program halts if and only if all
//! proofs are valid. Both verifiers have no public input and no public
//! output.
//!
//! Besides the memory, `StarkVerify` reads the Merkle authentication paths of
//! each proof as nondeterministic digests, which
//! `StarkVerify::update_nondeterminism` supplies.
//!
//! Both verifiers construct `StarkVerify` with the dynamic memory layout, as
//! section *Metrics* requires.
//!
//! # The feature `proof-hints`
//!
//! A `StarkVerify` that verifies STIR takes a third argument,
//! `_ *claim *proof *proof_hints`, and reads the proof hints, which
//! `StarkVerify::proof_hints` computes from the claim and the proof, from
//! memory at that address. With the feature `proof-hints`, the verifiers
//! push [`PROOF_HINTS_ADDRESSES`]`[i]` before the `i`-th call of
//! `StarkVerify`, and the nondeterminism writes the hints of the `i`-th pair
//! there. Without the feature, the harness builds against a `StarkVerify`
//! with two arguments. The feature changes how the verifier is called, not
//! what is measured: the same commit of the harness measures both sides of a
//! change to the interface of `StarkVerify`, the predecessor without the
//! feature and the candidate with it.
//!
//! # The feature `plonk-air`
//!
//! With the feature `plonk-air`, which implies `proof-hints`, the two-to-one
//! verifier defers the AIR relation of both proofs: each `StarkVerify` takes
//! a fourth argument, the address [`AIR_RECORD_ADDRESSES`]`[i]`, and writes
//! the input of the AIR relation of its proof there instead of checking the
//! relation. Then tasm-lib's `PlonkChecks` checks a PLONK proof that both
//! relations hold, reading the records, and writes three evaluation
//! obligations. The nondeterminism holds the PLONK proof: the two roots as
//! secret input, after anything `StarkVerify` reads, the values in memory at
//! [`PLONK_VALUES_ADDRESS`], the blinder of each copy in its record, and the
//! witnesses of the obligations. The claim
//! holds the obligations. The parameters of the PLONK proof come from
//! [`plonk`]. The single verifier does not change.

use tasm_lib::field;
use tasm_lib::memory::FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS;
use tasm_lib::memory::encode_to_memory;
use tasm_lib::prelude::Library;
use tasm_lib::prelude::TasmObject;
use tasm_lib::triton_vm::example_programs::FIBONACCI_SEQUENCE;
use tasm_lib::triton_vm::prelude::*;
#[cfg(feature = "plonk-air")]
use tasm_lib::verifier::plonk::{
    air_inputs::{key_code, record},
    checks::{PlonkChecks, pair_code},
    deferred::{Key, Shape, Term},
    prover,
    prover::Circuit,
};
use tasm_lib::verifier::stark_verify::StarkVerify;

/// The addresses of the proof hints of the first and the second proof that a
/// verifier verifies, with the feature `proof-hints`. They lie in page 0, as
/// `StarkVerify` requires, and the hints of one proof span fewer than 2^30
/// words for every padded height the harness proves.
#[cfg(feature = "proof-hints")]
pub const PROOF_HINTS_ADDRESSES: [u64; 2] = [1 << 30, 1 << 31];

/// The addresses of the records of the AIR relations of the two proofs, and
/// of the values of the PLONK proof, with the feature `plonk-air`. They lie
/// in page 0 above the proof hints.
#[cfg(feature = "plonk-air")]
pub const AIR_RECORD_ADDRESSES: [u64; 2] = [3 << 30, (3 << 30) + (1 << 16)];
#[cfg(feature = "plonk-air")]
pub const PLONK_VALUES_ADDRESS: u64 = (3 << 30) + (2 << 16);

/// The padded height of the proofs of the two-to-one verifier for which the
/// obligations of its PLONK proof are direct: their domain is the domain of
/// the low-degree test of a proof of this padded height. The workload has it.
/// For a larger padded height, the obligations get rounds; for a smaller
/// one, the verifier of Triton VM rejects them (`UnsupportedObligation`).
#[cfg(feature = "plonk-air")]
pub const PLONK_PADDED_HEIGHT: usize = 1 << 18;

/// The parameters of the PLONK proof of the two-to-one verifier, with the
/// feature `plonk-air`: the snippet `PlonkChecks`, whose table of roots of
/// the fixed polynomials takes a low-degree extension per entry, and the
/// circuit of each key. Computed once.
///
/// The keys are those of the proofs the recursion chain verifies: the base
/// proof, without obligations, and the proofs of the two-to-one verifier at
/// [`PLONK_PADDED_HEIGHT`], whose three obligations are direct with two
/// distinct points and exponent 3. The table has the pairs of equal keys.
#[cfg(feature = "plonk-air")]
pub struct Plonk {
    pub snippet: PlonkChecks,
    pub circuits: Vec<(Key, Circuit)>,
}

#[cfg(feature = "plonk-air")]
impl Plonk {
    pub fn circuit(&self, key: Key) -> &Circuit {
        let circuit = self.circuits.iter().find(|(k, _)| *k == key);
        &circuit
            .unwrap_or_else(|| panic!("no circuit for {key:?}"))
            .1
    }
}

#[cfg(feature = "plonk-air")]
pub fn plonk() -> &'static Plonk {
    static PLONK: std::sync::OnceLock<Plonk> = std::sync::OnceLock::new();
    PLONK.get_or_init(|| {
        let log2_n = 16;
        let stark = Stark::default();
        let keys = [
            Key {
                log2_padded_height: BASE_PADDED_HEIGHT.ilog2(),
                term: None,
            },
            Key {
                log2_padded_height: PLONK_PADDED_HEIGHT.ilog2(),
                term: Some(Term { groups: 2, e: 3 }),
            },
        ];
        let shapes = keys.map(|key| Shape::new(&stark, key));
        let max_inputs = shapes.iter().map(Shape::num_cells).max().unwrap()
            + tasm_lib::verifier::plonk::air_inputs::NUM_CIRCUIT_INPUTS;
        let num_input_rows = max_inputs.div_ceil(3);
        let circuits = keys
            .into_iter()
            .zip(&shapes)
            .map(|(key, shape)| (key, Circuit::with_shape(log2_n, num_input_rows, shape)))
            .collect::<Vec<_>>();
        let ldt = stark.ldt(PLONK_PADDED_HEIGHT).unwrap();
        let domain = ldt.initial_domain();
        let mut snippet = PlonkChecks {
            log2_n,
            num_input_rows,
            log2_domain_length: domain.len().ilog2(),
            domain_offset: domain.offset(),
            degree_bound_dy: stark.ldt_degree_bound(&*ldt).try_into().unwrap(),
            roots: vec![],
        };
        snippet.roots = circuits
            .iter()
            .map(|(key, circuit)| {
                let code = key_code(key);
                (
                    pair_code([code, code]),
                    prover::fixed_root(&snippet, [circuit, circuit]),
                )
            })
            .collect();
        Plonk { snippet, circuits }
    })
}

/// The instructions that push the address of the record of the AIR relation
/// of the `i`-th proof, with the feature `plonk-air`; none without it.
fn push_air_record_address(i: usize) -> Vec<LabelledInstruction> {
    #[cfg(feature = "plonk-air")]
    return triton_asm!(push {AIR_RECORD_ADDRESSES[i]});
    #[cfg(not(feature = "plonk-air"))]
    {
        let _ = i;
        vec![]
    }
}

/// The instructions that push the address of the proof hints of the `i`-th
/// proof, with the feature `proof-hints`; none without it.
fn push_proof_hints_address(i: usize) -> Vec<LabelledInstruction> {
    #[cfg(feature = "proof-hints")]
    return triton_asm!(push {PROOF_HINTS_ADDRESSES[i]});
    #[cfg(not(feature = "proof-hints"))]
    {
        let _ = i;
        vec![]
    }
}

/// The padded height of the trace of the base program on the base input.
pub const BASE_PADDED_HEIGHT: usize = 1 << 20;

/// A Triton VM program built from tasm-lib snippets.
pub trait TritonProgram {
    /// The program's complete code, and the [`Library`] that was used to
    /// import the tasm-lib snippets that the code calls. The code is
    /// complete: it ends with the code of every imported snippet. The library
    /// is returned too, so that callers can see which snippets were
    /// imported.
    fn library_and_code(&self) -> (Library, Vec<LabelledInstruction>);

    /// The program that Triton VM runs.
    fn program(&self) -> Program {
        let (_, code) = self.library_and_code();
        Program::new(&code)
    }
}

/// The data for one run of a program: everything the program reads, public
/// and secret. From it follow the claim that a proof of the run proves, and
/// the nondeterminism to run the program with.
pub trait SecretWitness {
    /// The program that reads this witness.
    fn program(&self) -> Program;

    /// The program's public input.
    fn standard_input(&self) -> PublicInput {
        PublicInput::default()
    }

    /// The program's public output.
    fn output(&self) -> Vec<BFieldElement> {
        vec![]
    }

    /// The claim that a proof of this run proves.
    fn claim(&self) -> Claim {
        Claim::about_program(&self.program())
            .with_input(self.standard_input().individual_tokens)
            .with_output(self.output())
    }

    /// The nondeterminism of this run: secret input, digests and memory.
    fn nondeterminism(&self) -> NonDeterminism {
        NonDeterminism::default()
    }
}

/// A claim together with a proof of it.
#[derive(Debug, Clone)]
pub struct ProvenClaim {
    pub claim: Claim,
    pub proof: Proof,
}

/// The witness of the base program `FIBONACCI_SEQUENCE` of triton-vm, which
/// reads `n` from public input and writes the `n`-th Fibonacci number.
#[derive(Debug, Clone, Copy)]
pub struct BaseWitness {
    pub n: u64,
}

impl SecretWitness for BaseWitness {
    fn program(&self) -> Program {
        FIBONACCI_SEQUENCE.clone()
    }

    fn standard_input(&self) -> PublicInput {
        bfe_vec![self.n].into()
    }

    /// The `n`-th Fibonacci number, computed by running the base program,
    /// which takes a fraction of a second.
    fn output(&self) -> Vec<BFieldElement> {
        VM::run(self.program(), self.standard_input(), self.nondeterminism()).unwrap()
    }
}

impl BaseWitness {
    /// The padded height of the trace of the base program on input `n`.
    pub fn padded_height(&self) -> usize {
        let (aet, _) =
            VM::trace_execution(self.program(), self.standard_input(), self.nondeterminism())
                .unwrap();
        aet.padded_height()
    }

    /// Find the base input by binary search: return the witness with the
    /// largest integer `n` for which the padded height of the trace of the
    /// base program is [`BASE_PADDED_HEIGHT`]. Panics if no `n` gives exactly
    /// that padded height.
    ///
    /// The search assumes that the padded height is non-decreasing in `n`,
    /// which holds for `FIBONACCI_SEQUENCE` because each increment of `n` adds
    /// loop iterations. It doubles an upper bound `high` until the padded
    /// height at `high` exceeds [`BASE_PADDED_HEIGHT`], and then bisects.
    /// Throughout, the padded height at `low` is at most
    /// [`BASE_PADDED_HEIGHT`] and the padded height at `high` exceeds it.
    pub fn base_input() -> Self {
        let fits = |n| Self { n }.padded_height() <= BASE_PADDED_HEIGHT;
        let mut low = 0;
        let mut high = 1;
        while fits(high) {
            low = high;
            high *= 2;
        }
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if fits(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        let witness = Self { n: low };
        assert_eq!(
            witness.padded_height(),
            BASE_PADDED_HEIGHT,
            "no input n gives the base program padded height {BASE_PADDED_HEIGHT}"
        );
        witness
    }
}

/// The single verifier of section *Metrics*, paragraph *The single
/// verifier*: it runs `StarkVerify` on the one pair of a
/// [`SingleVerifierWitness`]. It is not measured; `measure` profiles it.
#[derive(Debug, Clone, Copy)]
pub struct SingleVerifier;

/// The witness of the [`SingleVerifier`].
#[derive(Debug, Clone, BFieldCodec, TasmObject)]
pub struct SingleVerifierWitness {
    pub proof: Proof,
    pub claim: Claim,
}

impl TritonProgram for SingleVerifier {
    fn library_and_code(&self) -> (Library, Vec<LabelledInstruction>) {
        let mut library = Library::new();
        let stark_verify = library.import(Box::new(StarkVerify::new_with_dynamic_layout(
            Stark::default(),
        )));
        let claim = field!(SingleVerifierWitness::claim);
        let proof = field!(SingleVerifierWitness::proof);

        let code = triton_asm! {
            push {FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS}
            // _ *witness

            dup 0 {&claim}
            dup 1 {&proof}
            {&push_proof_hints_address(0)}
            // _ *witness *claim *proof [*proof_hints]

            call {stark_verify}
            // _ *witness

            halt

            {&library.all_imports()}
        };
        (library, code)
    }
}

impl SecretWitness for SingleVerifierWitness {
    fn program(&self) -> Program {
        SingleVerifier.program()
    }

    fn nondeterminism(&self) -> NonDeterminism {
        verifier_nondeterminism(self, &[(&self.claim, &self.proof)])
    }
}

/// The two-to-one verifier of section *Metrics*, paragraph *The program*: it
/// runs `StarkVerify` on the two pairs of a [`TwoToOneVerifierWitness`].
#[derive(Debug, Clone, Copy)]
pub struct TwoToOneVerifier;

/// The witness of the [`TwoToOneVerifier`].
#[derive(Debug, Clone, BFieldCodec, TasmObject)]
pub struct TwoToOneVerifierWitness {
    pub proof_1: Proof,
    pub claim_1: Claim,
    pub proof_2: Proof,
    pub claim_2: Claim,
}

impl TritonProgram for TwoToOneVerifier {
    fn library_and_code(&self) -> (Library, Vec<LabelledInstruction>) {
        let mut library = Library::new();
        let stark_verify = StarkVerify::new_with_dynamic_layout(Stark::default());
        #[cfg(feature = "plonk-air")]
        let stark_verify = stark_verify.deferring_air();
        let stark_verify = library.import(Box::new(stark_verify));
        #[cfg(feature = "plonk-air")]
        let check_air = {
            let plonk_checks = library.import(Box::new(plonk().snippet.clone()));
            triton_asm!(
                push {AIR_RECORD_ADDRESSES[0]}
                push {AIR_RECORD_ADDRESSES[1]}
                push {PLONK_VALUES_ADDRESS}
                call {plonk_checks}
            )
        };
        #[cfg(not(feature = "plonk-air"))]
        let check_air: Vec<LabelledInstruction> = vec![];
        let claim_1 = field!(TwoToOneVerifierWitness::claim_1);
        let proof_1 = field!(TwoToOneVerifierWitness::proof_1);
        let claim_2 = field!(TwoToOneVerifierWitness::claim_2);
        let proof_2 = field!(TwoToOneVerifierWitness::proof_2);

        let code = triton_asm! {
            push {FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS}
            // _ *witness

            dup 0 {&claim_1}
            dup 1 {&proof_1}
            {&push_proof_hints_address(0)}
            {&push_air_record_address(0)}
            // _ *witness *claim_1 *proof_1 [*proof_hints_1] [*air_record_1]

            call {stark_verify}
            // _ *witness

            dup 0 {&claim_2}
            dup 1 {&proof_2}
            {&push_proof_hints_address(1)}
            {&push_air_record_address(1)}
            // _ *witness *claim_2 *proof_2 [*proof_hints_2] [*air_record_2]

            call {stark_verify}
            // _ *witness

            {&check_air}
            // _ *witness

            halt

            {&library.all_imports()}
        };
        (library, code)
    }
}

impl SecretWitness for TwoToOneVerifierWitness {
    fn program(&self) -> Program {
        TwoToOneVerifier.program()
    }

    #[cfg(feature = "plonk-air")]
    fn claim(&self) -> Claim {
        let snippet = &plonk().snippet;
        let obligations = self
            .plonk_proof()
            .witnesses
            .iter()
            .map(|w| {
                let num_points = u32::try_from(w.points.len()).unwrap();
                w.obligation(snippet.degree_bound_dy - 2 + num_points)
                    .unwrap()
            })
            .collect();
        Claim::about_program(&self.program()).with_obligations(obligations)
    }

    fn nondeterminism(&self) -> NonDeterminism {
        let pairs = [
            (&self.claim_1, &self.proof_1),
            (&self.claim_2, &self.proof_2),
        ];
        let nondeterminism = verifier_nondeterminism(self, &pairs);
        #[cfg(feature = "plonk-air")]
        let nondeterminism = {
            let mut nondeterminism = nondeterminism;
            let proof = self.plonk_proof();
            nondeterminism.individual_tokens.extend(proof.tokens());
            let write_xfe =
                |ram: &mut std::collections::HashMap<_, _>, address: u64, x: XFieldElement| {
                    for (k, &c) in x.coefficients.iter().enumerate() {
                        ram.insert(bfe!(address + k as u64), c);
                    }
                };
            for (j, &blinder) in proof.blinders.iter().enumerate() {
                let address = AIR_RECORD_ADDRESSES[j] + record::BLINDER as u64;
                write_xfe(&mut nondeterminism.ram, address, blinder);
            }
            for (i, &value) in proof.values.iter().enumerate() {
                write_xfe(
                    &mut nondeterminism.ram,
                    PLONK_VALUES_ADDRESS + 3 * i as u64,
                    value,
                );
            }
            nondeterminism.with_obligations(proof.witnesses.to_vec())
        };
        nondeterminism
    }
}

#[cfg(feature = "plonk-air")]
impl TwoToOneVerifierWitness {
    /// The PLONK proof that the AIR relations of both proofs hold, with the
    /// blinding drawn from the seed of [`crate::prover::SEED`].
    ///
    /// The input of the circuits comes from a first run of the two-to-one
    /// verifier without the PLONK proof, which stops when `PlonkChecks` reads
    /// the first root: the records of both proofs and their regions are in
    /// memory by then.
    pub fn plonk_proof(&self) -> prover::PlonkProof {
        use tasm_lib::verifier::plonk::air_inputs::AirInputs;
        use tasm_lib::verifier::plonk::deferred::read_cells;
        let plonk = plonk();
        let stark = Stark::default();
        let pairs = [
            (&self.claim_1, &self.proof_1),
            (&self.claim_2, &self.proof_2),
        ];
        let mut state = VMState::new(
            self.program(),
            PublicInput::default(),
            verifier_nondeterminism(self, &pairs),
        );
        state
            .run()
            .expect_err("the first run needs the PLONK proof");
        let word = |a: BFieldElement| state.ram.get(&a).copied().unwrap_or_default();
        let copies = std::array::from_fn::<_, 2, _>(|j| {
            let record = bfe!(AIR_RECORD_ADDRESSES[j]);
            let (key, cells) = read_cells(&stark, word, record);
            let binding =
                std::array::from_fn(|i| word(record + bfe!((record::BINDING + i) as u64)));
            let (claim, proof) = pairs[j];
            let air = AirInputs::of(&stark, claim, proof).unwrap().inputs();
            (
                key,
                prover::CopyInput {
                    air,
                    cells,
                    binding,
                },
            )
        });
        prover::prove(
            &plonk.snippet,
            copies.each_ref().map(|(key, _)| plonk.circuit(*key)),
            copies.each_ref().map(|(_, input)| input),
            crate::prover::SEED,
        )
    }
}

impl TwoToOneVerifierWitness {
    /// The witness of the workload: the pairs `first` and `second`, which
    /// prove different claims.
    pub fn pair(first: &ProvenClaim, second: &ProvenClaim) -> Self {
        Self {
            proof_1: first.proof.clone(),
            claim_1: first.claim.clone(),
            proof_2: second.proof.clone(),
            claim_2: second.claim.clone(),
        }
    }

    /// The witness in which both pairs are `proven`. Running the two-to-one
    /// verifier on it verifies the same proof twice, which is how every
    /// proof after the first in the recursion chain is made.
    pub fn twice(proven: &ProvenClaim) -> Self {
        Self {
            proof_1: proven.proof.clone(),
            claim_1: proven.claim.clone(),
            proof_2: proven.proof.clone(),
            claim_2: proven.claim.clone(),
        }
    }
}

/// The nondeterminism with which a verifier program accepts `witness`.
///
/// A verifier reads two kinds of nondeterminism:
///
/// - Memory. The program expects `witness`, which contains the claims and
///   proofs, encoded at `FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS`,
///   and locates each claim and proof inside it with `field!`.
/// - Digests. For every proof, `StarkVerify` reads the Merkle authentication
///   paths of the revealed rows from the stream of nondeterministic digests,
///   not from memory. `StarkVerify::update_nondeterminism` appends them for
///   one (claim, proof) pair. With the feature `proof-hints`, the proof
///   hints of the `i`-th pair are written to memory at
///   [`PROOF_HINTS_ADDRESSES`]`[i]` too.
///
/// `pairs` lists the claims and proofs inside `witness` again, in the order
/// in which the program calls `StarkVerify` on them. The digest stream is
/// read in that same order, so a different order makes the program crash.
fn verifier_nondeterminism<T: BFieldCodec>(
    witness: &T,
    pairs: &[(&Claim, &Proof)],
) -> NonDeterminism {
    let mut nondeterminism = NonDeterminism::default();
    encode_to_memory(
        &mut nondeterminism.ram,
        FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS,
        witness,
    );
    let stark_verify = StarkVerify::new_with_dynamic_layout(Stark::default());
    for (i, (claim, proof)) in pairs.iter().enumerate() {
        stark_verify.update_nondeterminism(&mut nondeterminism, proof, claim);
        #[cfg(feature = "proof-hints")]
        stark_verify
            .proof_hints(proof, claim)
            .write_to_memory(&mut nondeterminism.ram, bfe!(PROOF_HINTS_ADDRESSES[i]));
        #[cfg(not(feature = "proof-hints"))]
        let _ = i;
    }
    nondeterminism
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prover::ProverJob;

    fn proven_base_claim() -> ProvenClaim {
        let job = ProverJob::from(&BaseWitness { n: 10 });
        let (proof, _) = job.prove();
        ProvenClaim {
            claim: job.claim,
            proof,
        }
    }

    #[test]
    fn single_verifier_accepts_an_honest_proof() {
        let ProvenClaim { claim, proof } = proven_base_claim();
        let witness = SingleVerifierWitness { proof, claim };
        VM::run(
            witness.program(),
            witness.standard_input(),
            witness.nondeterminism(),
        )
        .unwrap();
    }

    #[test]
    fn single_verifier_rejects_a_proof_of_another_claim() {
        let ProvenClaim { claim, proof } = proven_base_claim();
        let honest = SingleVerifierWitness { proof, claim };
        let mut forged = honest.clone();
        forged.claim.output[0] += bfe!(1);

        // Replace the honest witness in memory with the forged one, which has
        // the same length.
        let mut nondeterminism = honest.nondeterminism();
        encode_to_memory(
            &mut nondeterminism.ram,
            FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS,
            &forged,
        );
        assert!(VM::run(honest.program(), [].into(), nondeterminism).is_err());
    }

    #[test]
    fn two_to_one_verifier_accepts_two_honest_proofs() {
        let witness = TwoToOneVerifierWitness::twice(&proven_base_claim());
        VM::run(
            witness.program(),
            witness.standard_input(),
            witness.nondeterminism(),
        )
        .unwrap();
    }

    /// With the feature `plonk-air`, the two-to-one verifier writes the
    /// obligations of its claim.
    #[cfg(feature = "plonk-air")]
    #[test]
    fn two_to_one_verifier_writes_the_obligations_of_its_claim() {
        use tasm_lib::triton_vm::obligation::Obligation;
        let first = proven_base_claim();
        let second = {
            let job = ProverJob::from(&BaseWitness { n: 11 });
            let (proof, _) = job.prove();
            ProvenClaim {
                claim: job.claim,
                proof,
            }
        };
        let witness = TwoToOneVerifierWitness::pair(&first, &second);
        let mut vm = VMState::new(
            witness.program(),
            witness.standard_input(),
            witness.nondeterminism(),
        );
        vm.run().unwrap();
        let claim = witness.claim();
        assert_eq!(3, claim.obligations.len());
        assert_eq!(Obligation::stream(&claim.obligations), vm.obligation_stream);
    }
}
