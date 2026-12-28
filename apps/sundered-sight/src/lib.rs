//! What the binary reads from the command line before it runs a frontend: which frontend,
//! and the arguments that frontend reads (spec 0006, 3a.5 settled point 8).

mod frontend_name;
mod launch;
mod launch_error;

pub use frontend_name::FrontendName;
pub use launch::Launch;
pub use launch_error::LaunchError;
