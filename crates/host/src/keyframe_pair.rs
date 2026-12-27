use view::BeliefLocation;

#[derive(Debug)]
pub struct KeyframePair {
    previous: BeliefLocation,
    latest: BeliefLocation,
}

impl KeyframePair {
    pub fn still(location: BeliefLocation) -> Self {
        Self {
            previous: location,
            latest: location,
        }
    }

    // Do we keep this?
    pub fn new(previous: BeliefLocation, latest: BeliefLocation) -> Self {
        Self { previous, latest }
    }

    pub fn shift(&mut self, shift_latest: BeliefLocation) {
        self.previous = self.latest;
        self.latest = shift_latest;
    }

    pub fn previous(&self) -> BeliefLocation {
        self.previous
    }

    pub fn latest(&self) -> BeliefLocation {
        self.latest
    }
}
