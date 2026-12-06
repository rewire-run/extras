#[allow(clippy::all, clippy::pedantic)]
mod rewire;

pub use rewire::*;

/// The loopback port rewire-viewer hosts `BridgeRegistryService` on.
pub const BRIDGE_REGISTRY_PORT: u16 = 9879;
