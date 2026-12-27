use std::io::{self, Write};

pub struct Progress {
    total: usize,
    completed: usize,
}

impl Progress {
    pub fn new(total: usize) -> Self {
        Self {
            total,
            completed: 0,
        }
    }

    pub fn increment(&mut self) {
        self.completed += 1;
        self.display();
    }

    fn display(&self) {
        print!("\rCompleted: {:03} / {:03}", self.completed, self.total);
        if let Err(_) = io::stdout().flush() {}
    }
}
