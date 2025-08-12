use std::{fs::File, io::Read};

enum BlockType {
    Paragraph,
    Header,
}

struct Block {
    block_type: BlockType,
    lines: Vec<String>,
}

impl Block {
    fn to_html(&self) -> Result<String, std::io::Error> {
        match self.block_type {
            BlockType::Header => {
                let header_line = &self.lines[0];
                parse_header_line(header_line)
            }

            BlockType::Paragraph => {
                let paragraph_block = self.lines.join(" ");
                Ok(format!("<p>{}</p>", paragraph_block))
            }
        }
    }
}
//
// fn parse_paragraph_block(paragraph_block: String) -> String {
//     format!("<p>{}</p>", paragraph_block)
// }

fn parse_header_line(input: &str) -> Result<String, std::io::Error> {
    let result: String;
    let trimmed_md_line = input.trim_start_matches("#");
    let init_line_size = input.len();
    let header_rank = init_line_size - trimmed_md_line.len();
    if 0 == header_rank || header_rank > 6 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid line to be parsed as header",
        ));
    }
    let header_content = input
        .chars()
        .skip(header_rank)
        .collect::<String>()
        .trim()
        .to_string();
    result = format!("<h{}>{}</h{}>", header_rank, header_content, header_rank);
    Ok(result)
}

fn group_line_blocks(lines: Vec<&str>) -> Vec<Block> {
    let mut result = Vec::new();
    let mut current_paraghaph_lines = Vec::new();

    fn commit_paragraph(result: &mut Vec<Block>, current_paraghaph_lines: &mut Vec<String>) {
        if !current_paraghaph_lines.is_empty() {
            result.push(Block {
                block_type: BlockType::Paragraph,
                lines: current_paraghaph_lines.clone(),
            });
        }
        current_paraghaph_lines.clear();
    };

    for line in lines {
        match line {
            l if l.starts_with("#") => {
                commit_paragraph(&mut result, &mut current_paraghaph_lines);
                result.push(Block {
                    block_type: BlockType::Header,
                    lines: vec![l.to_string()],
                })
            }
            l if l.trim().is_empty() => commit_paragraph(&mut result, &mut current_paraghaph_lines),
            l => current_paraghaph_lines.push(l.to_string()),
        };
    }
    commit_paragraph(&mut result, &mut current_paraghaph_lines);
    return result;
}

fn parse_file(input_text: String) -> Result<String, std::io::Error> {
    let lines = input_text.lines().collect();
    let blocks = group_line_blocks(lines);
    let html: Result<Vec<String>, _> = blocks.iter().map(|block| block.to_html()).collect();
    Ok(html?.join("\n"))
    // k(input)
}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    return Ok(content);
}

fn main() {
    let file_content;
    file_content = match read_file("./test.md") {
        Err(err) => panic!("panic, from : {}", err),
        Ok(content) => content,
    };
    println!("I tried to read: {}", file_content);
    let html = match parse_file(file_content) {
        Err(_) => panic!("your parser shit bruv"),
        Ok(html) => html,
    };
    println!("Tried parsing to html: {}", html)
}
