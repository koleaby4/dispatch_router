use dispatch_router::job::Job;

fn main() {
    let trousers = Job::new("trousers", "Amazon".to_string());
    println!("{:?}", trousers);
}
