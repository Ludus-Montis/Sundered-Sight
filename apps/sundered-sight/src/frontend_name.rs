/// The frontends the binary can run, by the name `--frontend` gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontendName {
    /// The Bevy client: the default, and for now the only one.
    #[default]
    Bevy,
}

impl FrontendName {
    /// Every frontend the binary can run.
    ///
    /// Kept by hand with `name`: a new variant needs a `name` arm and the binary's `match`
    /// (both checked by the compiler) and an entry here (not checked). With a second
    /// frontend, derive both instead, with strum's `EnumIter` and `IntoStaticStr`/`EnumString`
    /// (`serialize_all = "kebab-case"`), so a variant is listed and named from its own line
    /// (spec 0006, 3a.5 settled point 8).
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
