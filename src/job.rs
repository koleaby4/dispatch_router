#[derive(Debug)]
enum JobStatus {
    Pending,
    Delivered,
    Failed,
}

#[derive(Debug, PartialEq)]
enum DispatchError {
    AlreadyDelivered,
    RetriesExhausted,
}

#[derive(Debug)]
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
}
