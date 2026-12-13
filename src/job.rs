use std::fmt::{Debug, Display};

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Delivered,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DispatchError {
    AlreadyDelivered,
    RetriesExhausted,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Job<T> {
    pub payload: T,
    pub source: String,
    attempts: u8,
    status: JobStatus,
}

impl<T> Job<T> {
    pub fn new(payload: T, source: String) -> Self {
        Job {
            payload,
            source,
            attempts: 0,
            status: JobStatus::Pending,
        }
    }
    pub fn is_delivered(&self) -> bool {
        self.status == JobStatus::Delivered
    }
    pub fn attempts(&self) -> u8 {
        self.attempts
    }
}
impl<T: Display + Debug> Job<T> {
    pub fn mark_delivered(&mut self) -> Result<(), String> {
        if self.status == JobStatus::Delivered {
            Err(format!(
                "cannot mark_delivered() {:?} -> already delivered",
                self
            ))
        } else {
            self.status = JobStatus::Delivered;
            Ok(())
        }
    }
}
