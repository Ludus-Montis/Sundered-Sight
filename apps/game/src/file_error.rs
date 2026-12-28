/// What went wrong in one content file, before [`ContentError`](crate::ContentError) names it.
pub(crate) enum FileError {
    /// It isn't JSON5 of the expected shape.
    Parse(String),
    /// A value or reference in it isn't valid.
    Invalid(String),
}
