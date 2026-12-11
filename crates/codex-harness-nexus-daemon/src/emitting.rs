//! The Nexus's side of its emissions: each one a typed value, sent to its
//! paired translator process on the emission lane, and its outcome read
//! back. What the translator does with it is the translator's; the Nexus
//! knows only the value it sent and the value it was answered with, or that
//! the emission went unobserved.

use codex_harness_nexus::emission::{
    ClaimIdentity_Data, Emission, FindRollout_Data, IdentityClaim_Data, Install_Data, Outcome,
    RolloutFinding_Data, RolloutIdentity_Data, RolloutReading_Data,
};
use codex_harness_nexus::{Carried, Watch};
use harness::FilePath;
use meta_signal_codex_harness_nexus::Installations;
use nexus_exchange::ValidAdmission;
use nexus_serving::{EmissionLane, Emitting as _, Unobserved};

/// The translator process the Nexus is paired with, as the Nexus reaches
/// it: the emission lane to its public socket, and the admission every
/// emission frame is written and read within.
pub struct PairedTranslator {
    pub lane: EmissionLane,
    pub admission: ValidAdmission,
}

/// The outcome one emission is answered with, taken from the outcome the
/// translator sent; the outcome of another emission is no answer to it.
pub trait Answered: Sized {
    fn answered(outcome: Outcome) -> Option<Self>;
}

impl Answered for RolloutFinding_Data {
    fn answered(outcome: Outcome) -> Option<Self> {
        match outcome {
            Outcome::RolloutFinding(finding) => Some(finding),
            _ => None,
        }
    }
}

impl Answered for Installations {
    fn answered(outcome: Outcome) -> Option<Self> {
        match outcome {
            Outcome::Installing(installations) => Some(installations),
            _ => None,
        }
    }
}

impl Answered for IdentityClaim_Data {
    fn answered(outcome: Outcome) -> Option<Self> {
        match outcome {
            Outcome::IdentityClaim(claim) => Some(claim),
            _ => None,
        }
    }
}

impl Answered for RolloutReading_Data {
    fn answered(outcome: Outcome) -> Option<Self> {
        match outcome {
            Outcome::RolloutReading(reading) => Some(reading),
            _ => None,
        }
    }
}

impl Answered for RolloutIdentity_Data {
    fn answered(outcome: Outcome) -> Option<Self> {
        match outcome {
            Outcome::RolloutIdentity(identity) => Some(identity),
            _ => None,
        }
    }
}

pub trait Carrying {
    /// Sends one emission and reads back the outcome it is answered with. An
    /// emission that goes unobserved is the `Unobserved` it went unobserved
    /// as; an outcome of another emission is one the emission's answer was
    /// never read from, so the lane went unanswered.
    fn carry<Answer: Answered>(&self, emission: Emission) -> Result<Answer, Unobserved>;
}

impl Carrying for PairedTranslator {
    fn carry<Answer: Answered>(&self, emission: Emission) -> Result<Answer, Unobserved> {
        let ValidAdmission {
            deadline,
            frame_capacity,
            ..
        } = self.admission;
        let outcome: Outcome = self
            .lane
            .emit::<_, Outcome>(&emission, deadline, frame_capacity)?;
        Answer::answered(outcome).ok_or(Unobserved::Unanswered)
    }
}

/// Each emission's outcome is the translator's answer as it came, or the
/// `Unobserved` the emission went unobserved as.
impl Carried<PairedTranslator> for FindRollout_Data {
    fn carried(&self, translator: &PairedTranslator) -> Result<RolloutFinding_Data, Unobserved> {
        translator.carry(Emission::FindRollout(self.clone()))
    }
}

impl Carried<PairedTranslator> for ClaimIdentity_Data {
    fn carried(&self, translator: &PairedTranslator) -> Result<IdentityClaim_Data, Unobserved> {
        translator.carry(Emission::ClaimIdentity(self.clone()))
    }
}

impl Carried<PairedTranslator> for Watch {
    fn carried(&self, translator: &PairedTranslator) -> Result<RolloutReading_Data, Unobserved> {
        translator.carry(Emission::ReadRollout(self.clone()))
    }
}

impl Carried<PairedTranslator> for FilePath {
    fn carried(&self, translator: &PairedTranslator) -> Result<RolloutIdentity_Data, Unobserved> {
        translator.carry(Emission::IdentifyRollout(self.clone()))
    }
}

impl Carried<PairedTranslator> for Install_Data {
    fn carried(&self, translator: &PairedTranslator) -> Result<Installations, Unobserved> {
        translator.carry(Emission::Install(self.clone()))
    }
}
