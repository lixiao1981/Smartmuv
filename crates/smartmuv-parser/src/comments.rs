use smartmuv_core::ir::SolanaAnnotation;
use regex::Regex;

pub struct DocCommentParser;

impl DocCommentParser {
    pub fn parse(comments: &[String]) -> SolanaAnnotation {
        let mut annotation = SolanaAnnotation::default();
        // Regex to match @tag(value) inside comments
        // Note: comments passed here are usually raw strings from parser, e.g. "/// @payer(user)"
        let payer_re = Regex::new(r"@payer\(([^)]+)\)").unwrap();
        let space_re = Regex::new(r"@space\(([^)]+)\)").unwrap();
        let seed_re = Regex::new(r"@seed\(([^)]+)\)").unwrap();
        let program_id_re = Regex::new(r"@program_id\(([^)]+)\)").unwrap();

        for comment in comments {
            if let Some(caps) = payer_re.captures(comment) {
                annotation.payer = Some(caps[1].trim().to_string());
            }
            if let Some(caps) = space_re.captures(comment) {
                if let Ok(val) = caps[1].trim().parse::<u64>() {
                    annotation.space = Some(val);
                }
            }
            for caps in seed_re.captures_iter(comment) {
                annotation.seeds.push(caps[1].trim().to_string());
            }
            if let Some(caps) = program_id_re.captures(comment) {
                annotation.program_id = Some(caps[1].trim().to_string());
            }
        }
        annotation
    }
}
