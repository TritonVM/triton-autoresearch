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

use tasm_lib::field;
use tasm_lib::memory::FIRST_NON_DETERMINISTICALLY_INITIALIZED_MEMORY_ADDRESS;
use tasm_lib::memory::encode_to_memory;
use tasm_lib::prelude::Library;
use tasm_lib::prelude::TasmObject;
use tasm_lib::triton_vm::example_programs::FIBONACCI_SEQUENCE;
use tasm_lib::triton_vm::prelude::*;
use tasm_lib::verifier::stark_verify::StarkVerify;

/// The addresses of the proof hints of the first and the second proof that a
/// verifier verifies, with the feature `proof-hints`. They lie in page 0, as
/// `StarkVerify` requires, and the hints of one proof span fewer than 2^30
/// words for every padded height the harness proves.
#[cfg(feature = "proof-hints")]
pub const PROOF_HINTS_ADDRESSES: [u64; 2] = [1 << 30, 1 << 31];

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
        let stark_verify = library.import(Box::new(StarkVerify::new_with_dynamic_layout(
            Stark::default(),
        )));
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
            // _ *witness *claim_1 *proof_1 [*proof_hints_1]

            call {stark_verify}
            // _ *witness

            dup 0 {&claim_2}
            dup 1 {&proof_2}
            {&push_proof_hints_address(1)}
            // _ *witness *claim_2 *proof_2 [*proof_hints_2]

            call {stark_verify}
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

    fn nondeterminism(&self) -> NonDeterminism {
        let pairs = [
            (&self.claim_1, &self.proof_1),
            (&self.claim_2, &self.proof_2),
        ];
        verifier_nondeterminism(self, &pairs)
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
}
