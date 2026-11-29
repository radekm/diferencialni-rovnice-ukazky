//! Kontrola zápisu vzorců v učebnici (`guide/*.md`), aby se na GitHubu zobrazovaly správně.
//!
//! GitHub u inline vzorců `$...$` napřed zpracuje markdown, takže z `\,` (a dalších sekvencí
//! backslash + interpunkce, např. `\;`, `\!`, `\{`) udělá obyčejnou čárku. Takové vzorce se
//! musí psát jako $`...`$. Bloky ```math se nezpracovávají, tam je všechno v pořádku.
//! GitHub také nepovoluje makro `\operatorname`; používá se `\mathrm`. Desetinná čárka se píše
//! `\text{,}`, protože u `{,}` přidá MathJax 3 na GitHubu za čárku mezeru.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    /// Vrátí text mimo bloky ``` (i uvnitř citací `>`); řádky bloků nahradí prázdnými.
    fn text_outside_fences(source: &str) -> String {
        let mut in_fence = false;
        source
            .lines()
            .map(|line| {
                let stripped = line.trim_start().trim_start_matches(['>', ' ']);
                if stripped.starts_with("```") {
                    in_fence = !in_fence;
                    return "";
                }
                if in_fence { "" } else { line }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Je to backslash následovaný ASCII interpunkcí (markdownová escape sekvence)?
    fn has_markdown_escape(formula: &str) -> bool {
        let bytes = formula.as_bytes();
        bytes
            .windows(2)
            .any(|w| w[0] == b'\\' && w[1].is_ascii_punctuation())
    }

    /// Najde problémy v jednom souboru.
    fn problems(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        if source.replace("\\text{,}", "").contains("{,}") {
            found.push("desetinná čárka {,} (použij \\text{,})".to_owned());
        }
        if source.contains("\\operatorname") {
            found.push("\\operatorname (použij \\mathrm)".to_owned());
        }
        let text = text_outside_fences(source);
        let mut rest = text.as_str();
        while let Some(start) = rest.find('$') {
            let after = &rest[start + 1..];
            if let Some(inner) = after.strip_prefix('`') {
                // Zápis $`...`$: markdown uvnitř nezpracovává nic, je v pořádku.
                match inner.find("`$") {
                    Some(end) => {
                        if inner[..end].contains('\n') {
                            found.push(format!("vzorec přes více řádků: $`{}", &inner[..end]));
                        }
                        rest = &inner[end + 2..];
                    }
                    None => {
                        found.push("neuzavřené $`".to_owned());
                        break;
                    }
                }
                continue;
            }
            match after.find('$') {
                Some(end) => {
                    let formula = &after[..end];
                    if has_markdown_escape(formula) {
                        found.push(format!("${formula}$ (použij $`...`$)"));
                    }
                    rest = &after[end + 1..];
                }
                None => {
                    found.push("lichý počet znaků $".to_owned());
                    break;
                }
            }
        }
        found
    }

    #[test]
    fn detects_problems() {
        assert_eq!(problems("a $k\\,y$ b").len(), 1);
        assert!(problems("a $`k\\,y`$ b $x^2$").is_empty());
        assert!(problems("> ```math\n> k\\,y\n> ```\n").is_empty());
        assert_eq!(problems("$\\operatorname{Var}$").len(), 1);
        assert_eq!(problems("$0{,}05$").len(), 1);
        assert!(problems("$0\\text{,}05$").is_empty());
    }

    #[test]
    fn guide_formulas_render_on_github() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("guide");
        let mut all = Vec::new();
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "md") {
                let source = fs::read_to_string(&path).unwrap();
                for problem in problems(&source) {
                    all.push(format!("{}: {problem}", path.display()));
                }
            }
        }
        assert!(all.is_empty(), "{}", all.join("\n"));
    }
}
