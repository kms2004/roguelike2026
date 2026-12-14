use crate::TesterError;

pub struct Arguments {
    pub remainder: Vec<String>,
    pub runs_count: usize,
    pub show_summary: bool,
    pub show_loading: bool,
    pub show_oneline: bool,
}

impl std::default::Default for Arguments {
    fn default() -> Self {
        Self {
            remainder: Default::default(),
            runs_count: 1_000,
            show_summary: false,
            show_loading: false,
            show_oneline: false,
        }
    }
}

pub fn initial_parse() -> Result<(String, String, Arguments), TesterError> {
    // argument parsing
    let mut args = std::env::args();
    if args.len() < 3 {
        return Err(TesterError::NotEnoughArguments);
    }
    // entity patterns
    args.next();
    let entity_1_pattern = args.next().expect("Not enough arguments");
    let entity_2_pattern = args.next().expect("Not enough arguments");
    // let remainder = args.collect::<Vec<String>>();
    // auxillary arguments
    let mut arguments = Arguments::default();
    arguments.remainder = args.collect();
    parse_arguments(&mut arguments)?;
    Ok((entity_1_pattern, entity_2_pattern, arguments))
}

pub fn parse_arguments(args: &mut Arguments) -> Result<(), TesterError> {
    for i in 0..args.remainder.len() {
        let flag = args.remainder.get(i).expect("indexing within limits");
        if flag.eq("--summary") {
            args.show_summary = true;
        }
        if flag.contains("-r=") {
            if let Ok(value) = flag
                .strip_prefix("-r=")
                .expect("consistency")
                .parse::<usize>()
            {
                args.runs_count = value;
            } else {
                eprintln!("given number of runs isn't a value, breaking");
                return Err(TesterError::WrongArgument);
            }
        }
        if flag.eq("--loading") {
            args.show_loading = true;
        }
        if flag.eq("--oneline") {
            args.show_oneline = true;
        }
    }
    Ok(())
}
