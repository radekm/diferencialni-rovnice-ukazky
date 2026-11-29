//! Kontrola zápisu vzorců v učebnici (`guide/*.md`), aby se na GitHubu zobrazovaly správně.
//!
//! GitHub u inline vzorců `$...$` napřed zpracuje markdown: z `\,` udělá čárku, hvězdička může
//! zapnout kurzívu a vzorec uvnitř kurzívy se nevykreslí. Inline vzorce se proto píšou vždy
//! jako $`...`$. Bloky ```math se nezpracovávají, tam je všechno v pořádku.
//! GitHub také nepovoluje makro `\operatorname`; používá se `\mathrm`. Blok ```math nesmí být
//! odsazený v seznamu (GitHub ho ukáže jako kód). Desetinná čárka se píše
//! `\text{,}`, protože u `{,}` přidá MathJax 3 na GitHubu za čárku mezeru. Části úloh
//! „a) … b) …“ na po sobě jdoucích řádcích GitHub slije do jednoho odstavce, proto je mezi
//! nimi prázdný řádek.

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

    /// Najde problémy v jednom souboru.
    fn problems(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        if source.replace("\\text{,}", "").contains("{,}") {
            found.push("desetinná čárka {,} (použij \\text{,})".to_owned());
        }
        // Blok ```math odsazený v odrážce seznamu GitHub nevykreslí, ukáže ho jako kód.
        for line in source.lines() {
            if line.starts_with([' ', '\t']) && line.trim_start().starts_with("```math") {
                found.push(format!(
                    "odsazený blok ```math (v seznamu se nevykreslí): {line}"
                ));
            }
        }
        // Řádek „b) …“ hned pod neprázdným řádkem se připojí k předchozímu odstavci.
        let outside = text_outside_fences(source);
        let lines: Vec<&str> = outside.lines().collect();
        for pair in lines.windows(2) {
            let (previous, line) = (pair[0], pair[1]);
            let mut chars = line.chars();
            let is_part = matches!(chars.next(), Some('b'..='h'))
                && chars.next() == Some(')')
                && chars.next() == Some(' ');
            if is_part && !previous.trim().is_empty() && !previous.ends_with("  ") {
                found.push(format!("část úlohy bez prázdného řádku nad ní: {line}"));
            }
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
            // Obyčejný inline vzorec $...$: GitHub ho napřed zpracuje jako markdown.
            let preview: String = after.chars().take(40).collect();
            found.push(format!("${preview}… (piš vzorce jako $`...`$)"));
            match after.find('$') {
                Some(end) => rest = &after[end + 1..],
                None => break,
            }
        }
        found
    }

    #[test]
    fn detects_problems() {
        assert_eq!(problems("a $k\\,y$ b").len(), 1);
        assert_eq!(problems("a $x^2$ b").len(), 1);
        assert!(problems("a $`k\\,y`$ b $`x^2`$").is_empty());
        assert!(problems("> ```math\n> k\\,y\n> ```\n").is_empty());
        assert_eq!(problems("$`\\operatorname{Var}`$").len(), 1);
        assert_eq!(problems("$`0{,}05`$").len(), 1);
        assert!(problems("$`0\\text{,}05`$").is_empty());
        assert_eq!(problems("- bod:\n  ```math\n  x\n  ```\n").len(), 1);
        assert_eq!(problems("a) první\nb) druhá\n").len(), 1);
        assert!(problems("a) první\n\nb) druhá\n").is_empty());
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
