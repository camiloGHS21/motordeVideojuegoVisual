// Editor and launcher modules only for desktop builds
#[cfg(not(target_arch = "wasm32"))]
pub mod editor;
#[cfg(not(target_arch = "wasm32"))]
pub mod launcher;

// Game module available for all platforms
pub mod game;
pub mod state;

pub use state::AppState;
