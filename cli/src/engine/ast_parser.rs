use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRef {
    pub module: String,
    pub line: usize,
}

pub fn local_imports(content: &str) -> Vec<ImportRef> {
    let patterns = [
        Regex::new(r"^\s*(?:from|import)\s+([a-zA-Z_][\w\.]*)").unwrap(),
        Regex::new(r#"^\s*import\s+.*\s+from\s+['"](\.?\.?/[^'"]+|\.[^'"]+)['"]"#).unwrap(),
        Regex::new(r#"^\s*use\s+crate::([a-zA-Z_][\w:]*)"#).unwrap(),
        Regex::new(r#"^\s*mod\s+([a-zA-Z_][\w]*)\s*;"#).unwrap(),
    ];
    let mut imports = Vec::new();
    for (index, line) in content.lines().enumerate() {
        for regex in &patterns {
            if let Some(captures) = regex.captures(line) {
                let module = captures.get(1).unwrap().as_str().to_string();
                if module.starts_with('.')
                    || module.starts_with('/')
                    || line.trim_start().starts_with("use crate::")
                    || line.trim_start().starts_with("mod ")
                {
                    imports.push(ImportRef {
                        module,
                        line: index + 1,
                    });
                }
            }
        }
    }
    imports
}
