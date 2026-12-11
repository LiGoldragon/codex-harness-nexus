//! The Nexus's end of an emission: the value sent to its translator, and
//! the outcome it is answered with, or that the emission went unobserved.
//!
//! Hand-written: the generated `Emittable` is the world's end, the
//! translator's, and cannot fail; the Nexus's end can, and tells an emission
//! that was not observed apart from every answer the translator gives. The
//! operation that sent the emission is refused as `ReportFailure::Unobserved`
//! when its effect needs the outcome, and is recorded, answered
//! `Output::ReportedUnobserved`, when it does not.

use nexus::Unobserved;

use crate::emission::Emitted;

/// An emission carried to a translator: sent on the emission lane, and its
/// outcome read back. An emission that was not observed answered nothing,
/// and is the `Unobserved` it went unobserved as.
pub trait Carried<Translator>: Emitted {
    /// Sends this emission to `translator` and reads the outcome it is
    /// answered with.
    fn carried(&self, translator: &Translator) -> Result<Self::Outcome, Unobserved>;
}
