use view::BeliefLocation;

#[derive(Debug)]
pub struct KeyframePair {
    previous: BeliefLocation,
    latest: BeliefLocation,
}

impl KeyframePair {
    pub fn new(latest: BeliefLocation) -> Self {
        Self {
            previous: latest,
            latest,
        }
    }

    pub fn shift(&mut self, shift_latest: BeliefLocation) {
        self.previous = self.latest;
        self.latest = shift_latest;
    }
}
