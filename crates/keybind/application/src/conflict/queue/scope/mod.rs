use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum QueueScope {
    #[default]
    SharedSlots,
    AllSlots,
}

impl Layer for QueueScope {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_conflict::queue::QueueScope> for QueueScope {
    fn from(queue_scope: keybind_core_conflict::queue::QueueScope) -> Self {
        match queue_scope {
            keybind_core_conflict::queue::QueueScope::SharedSlots => Self::SharedSlots,
            keybind_core_conflict::queue::QueueScope::AllSlots => Self::AllSlots,
        }
    }
}

impl From<QueueScope> for keybind_core_conflict::queue::QueueScope {
    fn from(queue_scope: QueueScope) -> Self {
        match queue_scope {
            QueueScope::SharedSlots => Self::SharedSlots,
            QueueScope::AllSlots => Self::AllSlots,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scope_of_a_queue_survives_the_core() {
        let queue_scopes = [QueueScope::SharedSlots, QueueScope::AllSlots];

        let core_queue_scopes = queue_scopes.map(keybind_core_conflict::queue::QueueScope::from);

        assert_eq!(core_queue_scopes.map(QueueScope::from), queue_scopes);
    }
}
