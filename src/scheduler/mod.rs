/// Process scheduling and preemptive multitasking
///
/// Provides:
/// - Task/process management
/// - Context switching
/// - Scheduling algorithm (Round-robin priority-based)
/// - Sleep/wake mechanisms
///
/// # Design
///
/// The scheduler maintains multiple task queues by priority.
/// Timer interrupt triggers context switch.
/// We use ring buffer approach for efficient queue management.

pub mod task;
pub mod context;

use alloc::vec::Vec;
use crate::sync::Mutex;

pub use task::Task;

/// Scheduler state
pub struct Scheduler {
    tasks: Vec<Task>,
    current_task: usize,
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            tasks: Vec::new(),
            current_task: 0,
        }
    }

    pub fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub fn next_task(&mut self) -> Option<&mut Task> {
        if self.tasks.is_empty() {
            return None;
        }

        self.current_task = (self.current_task + 1) % self.tasks.len();
        self.tasks.get_mut(self.current_task)
    }

    pub fn current_task_mut(&mut self) -> Option<&mut Task> {
        self.tasks.get_mut(self.current_task)
    }
}

static SCHEDULER: Mutex<Option<Scheduler>> = Mutex::new(None);

pub fn init() {
    *SCHEDULER.lock() = Some(Scheduler::new());
}

pub fn run() -> ! {
    loop {
        crate::arch::cpu::halt();
    }
}
