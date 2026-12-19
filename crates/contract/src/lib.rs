//! The Codex Harness Nexus's contracts, each generated whole from its Ethos:
//! the public `signal`, the `meta` signal, the `matrix` the Nexus holds and
//! the `emission` it sends its translator. The Nexus works on these types and
//! makes no string and works on none: it matches on their variants. Every
//! Codex word and every rollout word is the translator's, under `codex`.

#[path = "generated/signal.rs"]
pub mod signal;

#[path = "generated/meta.rs"]
pub mod meta;

#[path = "generated/matrix.rs"]
pub mod matrix;

#[path = "generated/emission.rs"]
pub mod emission;

#[cfg(feature = "codex")]
pub mod codex;

/// A time the Nexus is configured with, and keeps only above zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Time {
    /// How long a Follow waits for its rollout to grow.
    Follow,
    /// How long each call to a Codex Server may take.
    Server,
}

impl std::fmt::Display for Time {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Follow => "Follow time",
            Self::Server => "Server time",
        })
    }
}

/// What either time may be: a time of zero or less is no time to wait or to
/// call within, so it is not kept. Written once, here, for both times: the
/// Nexus's Configure, the Matrix file's reading and its creation, and so the
/// configuration tool and the Nexus's start.
pub trait KeptTime {
    /// Whether it is a time that is kept: above zero.
    fn is_kept(&self) -> bool;
}

impl KeptTime for capsule::signal::Milliseconds {
    fn is_kept(&self) -> bool {
        self.0 > 0
    }
}

/// A configuration, or a change to one, that may hold a time not kept.
pub trait Timed {
    /// The first time it holds that is zero or less, with its value: none
    /// where every time it holds is above zero.
    fn unkept_time(&self) -> Option<(Time, capsule::signal::Milliseconds)>;
}

impl Timed for matrix::Configuration {
    fn unkept_time(&self) -> Option<(Time, capsule::signal::Milliseconds)> {
        [
            (Time::Follow, self.milliseconds),
            (Time::Server, self.server.milliseconds),
        ]
        .into_iter()
        .find(|(_, milliseconds)| !milliseconds.is_kept())
    }
}

impl Timed for meta::Set {
    fn unkept_time(&self) -> Option<(Time, capsule::signal::Milliseconds)> {
        let (time, milliseconds) = match self {
            Self::FollowTime(milliseconds) => (Time::Follow, *milliseconds),
            Self::Server(server) => (Time::Server, server.milliseconds),
            Self::Transcripts(_) | Self::Latest(_) => return None,
        };
        Some((time, milliseconds)).filter(|(_, milliseconds)| !milliseconds.is_kept())
    }
}

/// The translator carries each call to the Nexus as it was read: the Nexus's
/// sockets keep nobody out, so the caller goes no further. The bare signal is
/// the call, as the Communication Nexus's is.
#[cfg(feature = "codex")]
mod enveloping {
    use translator_contract::{Answered, Enveloping, NexusFailure};

    macro_rules! bare {
        ($contract:ident) => {
            impl Enveloping for crate::$contract::Input {
                type Caller = shared_translator::Caller;
                type Input = crate::$contract::Input;
                type Response = crate::$contract::Output;

                fn enveloped(_caller: shared_translator::Caller, input: Self::Input) -> Self {
                    input
                }
            }

            impl Answered for crate::$contract::Output {
                type Output = crate::$contract::Output;

                fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
                    Ok(response)
                }
            }
        };
    }

    bare!(signal);
    bare!(meta);
}
