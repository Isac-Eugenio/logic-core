use crate::structure::setup::setup::SetupSection;
use crate::structure::thread::thread::{ThreadRule, ThreadSection};

#[derive(Debug, Clone, PartialEq)]
pub struct BuildSection {
    pub setup: SetupSection,
    pub threads: Vec<ThreadSection>,
}

impl Default for BuildSection {
    fn default() -> Self {
        Self::new(SetupSection::new(0, 0), Vec::new())
    }
}

impl BuildSection {
    pub fn new(setup: SetupSection, threads: Vec<ThreadSection>) -> Self {
        Self { setup, threads }
    }

    pub fn with_setup(mut self, setup: SetupSection) -> Self {
        self.setup = setup;
        self
    }

    pub fn with_threads(mut self, threads: Vec<ThreadSection>) -> Self {
        self.threads = threads;
        self
    }

    pub fn add_thread(&mut self, thread: ThreadSection) {
        self.threads.push(thread);
    }

    pub fn find_thread(&self, name: &str) -> Option<&ThreadSection> {
        self.threads.iter().find(|t| t.name == name)
    }

    pub fn find_thread_mut(&mut self, name: &str) -> Option<&mut ThreadSection> {
        self.threads.iter_mut().find(|t| t.name == name)
    }

    pub fn thread_count(&self) -> usize {
        self.threads.len()
    }

    pub fn total_rules(&self) -> usize {
        self.threads.iter().map(|t| t.rules.len()).sum()
    }

    pub fn all_rules(&self) -> Vec<&ThreadRule> {
        self.threads.iter().flat_map(|t| t.rules.iter()).collect()
    }

    pub fn has_threads(&self) -> bool {
        !self.threads.is_empty()
    }
}