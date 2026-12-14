#[derive(Debug, Copy, PartialEq, Clone)]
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
    max_attempts: Option<u8>,
}

impl<T> Job<T> {
    pub fn new(payload: T, source: String, max_attempts: Option<u8>) -> Self {
        Job {
            payload,
            source,
            attempts: 0,
            status: JobStatus::Pending,
            max_attempts,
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

    pub fn status(&self) -> JobStatus {
        self.status
    }
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn max_attempts(&self) -> Option<u8> {
        self.max_attempts
    }

    pub fn record_delivery_attempt(&mut self) -> Result<(), DispatchError> {
        match self.max_attempts {
            Some(max_attempts) if self.attempts >= max_attempts => {
                self.status = JobStatus::Failed;
                Err(DispatchError::RetriesExhausted)
            }
            _ => {
                self.attempts += 1;
                Ok(())
            }
        }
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
