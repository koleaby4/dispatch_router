pub struct Config {
    pub payload: String,
    pub source: String,
    pub max_attempts: Option<u8>,
}

impl Config {
    pub fn new(args: &Vec<String>) -> Result<Self, String> {
        if args.len() < 3 || args.len() > 4 {
            return Err(
                "expected the following arguments: payload, source and max_attempts.".to_string(),
            );
        }

        let payload = args[1].clone();
        let source = args[2].clone();

        let mut max_attempts: Option<u8> = None;

        if args.len() == 4 {
            let max_attempts_ptr = &args[3];
            match max_attempts_ptr.parse::<u8>() {
                Ok(val) => max_attempts = Some(val),
                Err(err) => return Err(format!("error parsing max_attempts=`{max_attempts_ptr}`").to_string()),
            }
        }

        Ok(Config {
            payload,
            source,
            max_attempts,
        })
    }
}
