mod error;
mod opcode;
#[allow(clippy::module_inception)]
mod script;

pub use {
    error::ScriptError,
    script::{Command, Script},
};
