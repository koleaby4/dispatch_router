use dispatch_router::job::Job;

#[cfg(test)]
mod job_tests;

fn main() {
    let trousers = Job::new("trousers", "Amazon".to_string());
    println!("{:?}", trousers);
}
