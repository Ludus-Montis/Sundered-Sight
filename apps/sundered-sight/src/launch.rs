use std::path::PathBuf;

use crate::{FrontendName, LaunchError};

/// What the command line asks for: which frontend, where the content is, where the character
/// starts, and the arguments left for the frontend to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// The frontend to run: Bevy unless `--frontend` names another.
    pub frontend: FrontendName,
    /// The content folder `--content` names, if it does (Decision 0109-1).
    pub content: Option<PathBuf>,
    /// The space `--start` names to start in, if it does; else the content's own start (spec
    /// 0184, 4.1 point 5).
    pub start: Option<String>,
    /// The other arguments, in order and without the program name, for the frontend.
    pub args: Vec<String>,
}

/// The flags the binary reads itself; any other argument is the frontend's.
const FRONTEND: &str = "--frontend";
const CONTENT: &str = "--content";
const START: &str = "--start";

impl Launch {
    /// Reads the arguments as `std::env::args()` gives them, program name first.
    /// `--frontend <name>` picks the frontend, `--content <dir>` the content folder and
    /// `--start <space>` the space to start in; each may come anywhere, at most once, and is
    /// not passed on. Whether the content has that space is the game's to say.
    ///
    /// # Errors
    /// - [`LaunchError::MissingValue`] if a flag comes last.
    /// - [`LaunchError::Unknown`] if `--frontend` names no frontend the binary has.
    /// - [`LaunchError::Repeated`] if a flag is given more than once.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Launch, LaunchError> {
        let mut args = args.into_iter().skip(1);
        let (mut frontend, mut content, mut start) = (None, None, None);
        let mut rest = Vec::new();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                FRONTEND => {
                    let name = value_of(FRONTEND, args.next())?;
                    let named = FrontendName::named(&name).ok_or(LaunchError::Unknown(name))?;
                    set_once(&mut frontend, named, FRONTEND)?;
                }
                CONTENT => {
                    let folder = PathBuf::from(value_of(CONTENT, args.next())?);
                    set_once(&mut content, folder, CONTENT)?;
                }
                START => set_once(&mut start, value_of(START, args.next())?, START)?,
                _ => rest.push(arg),
            }
        }
        Ok(Launch {
            frontend: frontend.unwrap_or_default(),
            content,
            start,
            args: rest,
        })
    }
}

/// The value after `flag`, or an error if it came last.
fn value_of(flag: &'static str, value: Option<String>) -> Result<String, LaunchError> {
    value.ok_or(LaunchError::MissingValue(flag))
}

/// Sets `slot` to `value`, or fails if `flag` already set it.
fn set_once<T>(slot: &mut Option<T>, value: T, flag: &'static str) -> Result<(), LaunchError> {
    if slot.replace(value).is_some() {
        return Err(LaunchError::Repeated(flag));
    }
    Ok(())
}
