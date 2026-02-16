/// Task (process) abstraction
///
/// Represents a schedulable unit of execution.
/// Each task has:
/// - Unique ID
/// - Priority level
/// - CPU context (registers, stack)
/// - Virtual address space
/// - State (Ready, Running, Blocked, Terminated)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    /// Ready to run (in queue)
    Ready,
    /// Currently running
    Running,
    /// Blocked (waiting for I/O, event, etc.)
    Blocked,
    /// Terminated (but not yet reaped)
    Terminated,
}

/// Task priority level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low = 0,
    Normal = 1,
    High = 2,
    Realtime = 3,
}

/// Process task
pub struct Task {
    id: u64,
    priority: Priority,
    state: TaskState,
    // TODO: stack pointer, page table, context
}

impl Task {
    pub fn new(id: u64, priority: Priority) -> Self {
        Task {
            id,
            priority,
            state: TaskState::Ready,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn state(&self) -> TaskState {
        self.state
    }

    pub fn set_state(&mut self, state: TaskState) {
        self.state = state;
    }
}
