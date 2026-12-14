#[derive(PartialEq)]
pub enum JobStatus {
    Pending,
    Delivered,
    Failed,
}

#[derive(Debug, PartialEq)]
pub enum DispatchError {
    AlreadyDelivered,
    RetriesExhausted,
}

#[derive(PartialEq)]
pub struct Job<T> {
    payload: T,
    source: String,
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

    pub fn payload(&self) -> &T {
        &self.payload
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn mark_delivered(&mut self) -> Result<(), DispatchError> {
        if self.status == JobStatus::Delivered {
            Err(DispatchError::AlreadyDelivered)
        } else {
            self.status = JobStatus::Delivered;
            Ok(())
        }
    }
}
