use proc_macro::TokenStream;

pub fn preprocessing(stream: TokenStream) -> String {
    let text = stream.to_string();
    let mut chars: Vec<char> = text.chars().collect();
    let mut head = 0;
    while let Some(c) = chars.get(head) {
        match c {
            '#' => {
                while let Some(d) = chars.get(head + 1)
                    && *d == ' '
                {
                    chars.remove(head + 1);
                }
            }
            '(' => {
                while let Some(d) = chars.get(head - 1)
                    && *d == ' '
                {
                    chars.remove(head - 1);
                }
            }
            _ => (),
        };
        head += 1;
    }
    let mut output = String::new();
    for i in chars.iter() {
        output.push(*i);
    }
    output
}

pub fn extract_op(text: String) -> String {
    let mut op_at = text.find("#[operation_type(").expect("no operation_type");
    let op = text
        .split_at(op_at)
        .1
        .strip_prefix("#[operation_type(")
        .expect("no operation_type after finding it...");
    op_at = op.find(")]").expect("operation type doesn't end correctly");
    let op = op.split_at(op_at).0;
    op.to_string()
}

pub fn extract_name(text: String) -> String {
    let op_at = text.find("struct").expect("no struct");
    let op = text
        .split_at(op_at)
        .1
        .strip_prefix("struct")
        .expect("no struct after finding it");
    let mut ret = String::new();
    let mut op_iter = op.chars().into_iter();
    while let Some(c) = op_iter.next()
        && (c != '<' && c != '(' && c != '{')
    {
        ret.push(c);
    }
    ret
}

pub fn extract_attributes<const N: usize>(mut text: String, attribute: &str) -> Vec<String> {
    let mut output = Vec::new();
    let name = &mut String::new();
    let mut chars;
    while let Some(c_nr) = text.find(attribute) {
        text = text
            .split_at(c_nr)
            .1
            .strip_prefix(attribute)
            .expect("lacking attribute")
            .to_string();
        chars = text.chars();
        while let Some(c) = chars.next()
            && c != ':'
        {
            if c != ' ' {
                name.push(c);
            }
        }
        output.push(name.clone());
        name.clear();
    }
    output
}
