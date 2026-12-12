mod job;


fn main() {
    let trousers = job::Job::new("trousers", "Amazon".to_string());
    println!("{:?}", trousers);
}
