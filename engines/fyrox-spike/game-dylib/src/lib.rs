//! Wrapper for hot-reloadable plugin.
use fyrox_spike::{Game, fyrox::plugin::Plugin};

#[no_mangle]
pub fn fyrox_plugin() -> Box<dyn Plugin> {
    Box::new(Game::default())
}
