//! API settings. scripts/agent_edit.sh changes REVISION here.

/// Incremented by scripts/agent_edit.sh to simulate an agent's edit.
pub const REVISION: u32 = 0;

/// Largest request body accepted, in bytes.
pub const MAX_BODY_BYTES: usize = 1 << 20;
