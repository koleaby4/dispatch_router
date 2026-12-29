use dispatch_router::job::Job;
use std::env;
use dispatch_router::config::Config;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args);
    Job::new("trousers", "Amazon".to_string(), None);
}
