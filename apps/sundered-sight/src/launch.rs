use crate::{FrontendName, LaunchError};

/// What the command line asks for: which frontend, and the arguments left for it to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// The frontend to run: Bevy unless `--frontend` names another.
    pub frontend: FrontendName,
    /// The other arguments, in order and without the program name, for the frontend.
    pub args: Vec<String>,
}

impl Launch {
    /// Reads the arguments as `std::env::args()` gives them, program name first.
    /// `--frontend <name>`, anywhere, picks the frontend and is not passed on.
    ///
    /// # Errors
    /// - [`LaunchError::MissingName`] if `--frontend` comes last.
    /// - [`LaunchError::Unknown`] if it names no frontend the binary has.
    /// - [`LaunchError::Repeated`] if it is given more than once.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Launch, LaunchError> {
        let mut args = args.into_iter().skip(1);
        let mut frontend = None;
        let mut rest = Vec::new();
        while let Some(arg) = args.next() {
            if arg != "--frontend" {
                rest.push(arg);
                continue;
            }
            let name = args.next().ok_or(LaunchError::MissingName)?;
            let named = FrontendName::named(&name).ok_or(LaunchError::Unknown(name))?;
            if frontend.replace(named).is_some() {
                return Err(LaunchError::Repeated);
            }
        }
        Ok(Launch {
            frontend: frontend.unwrap_or_default(),
            args: rest,
        })
    }
}
