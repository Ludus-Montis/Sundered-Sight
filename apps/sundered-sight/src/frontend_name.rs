/// The frontends the binary can run, by the name `--frontend` gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontendName {
    /// The Bevy client: the default, and for now the only one.
    #[default]
    Bevy,
}

impl FrontendName {
    /// Every frontend the binary can run.
    pub const ALL: [FrontendName; 1] = [FrontendName::Bevy];

    /// The name `--frontend` gives it.
    pub fn name(self) -> &'static str {
        match self {
            FrontendName::Bevy => "bevy",
        }
    }

    /// The frontend `--frontend` names, if there is one by that name.
    pub fn named(name: &str) -> Option<FrontendName> {
        FrontendName::ALL
            .into_iter()
            .find(|frontend| frontend.name() == name)
    }
}
