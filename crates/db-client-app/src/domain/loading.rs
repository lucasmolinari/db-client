use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub(crate) enum Task {
    TestConnection,
    Connect(i64),
}

#[derive(Default)]
pub(crate) struct Loading(HashSet<Task>);

impl Loading {
    pub(crate) fn start(&mut self, task: Task) {
        self.0.insert(task);
    }

    pub(crate) fn finish(&mut self, task: Task) {
        self.0.remove(&task);
    }

    pub(crate) fn is(&self, task: Task) -> bool {
        self.0.contains(&task)
    }

    pub(crate) fn any(&self) -> bool {
        !self.0.is_empty()
    }
}
