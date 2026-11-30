//! Kontrola zápisu vzorců v učebnici (`guide/*.md`), aby se na GitHubu zobrazovaly správně.
//!
//! GitHub u inline vzorců `$...$` napřed zpracuje markdown: z `\,` udělá čárku, hvězdička může
//! zapnout kurzívu a vzorec uvnitř kurzívy se nevykreslí. Inline vzorce se proto píšou vždy
//! jako $`...`$. Bloky ```math se nezpracovávají, tam je všechno v pořádku.
//! GitHub také nepovoluje makro `\operatorname`; používá se `\mathrm`. Blok ```math nesmí být
//! odsazený v seznamu (GitHub ho ukáže jako kód). Desetinná čárka se píše
//! `\text{,}`, protože u `{,}` přidá MathJax 3 na GitHubu za čárku mezeru. Části úloh
//! „a) … b) …“ na po sobě jdoucích řádcích GitHub slije do jednoho odstavce, proto je mezi
//! nimi prázdný řádek. Uvnitř `\text{…}` v bloku ```math se nepíšou vnořené vzorce `$…$`
//! (nespoléháme na to, že je MathJax na GitHubu zpracuje); vzorec se dá mimo `\text`.
//! Uvnitř `<details>` (řešení) GitHub bloky ```math nevykreslí, proto se tam samostatné vzorce
//! píšou jako odstavec $`\displaystyle …`$.
//! Nadpisy neobsahují vzorce (GitHub z nich dělá nečitelné kotvy a osnova ukáže syrový TeX)
//! a vzorce v tabulkách neobsahují svislítko `|` (GitHub ho vezme jako hranici buňky).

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

    /// Obsahuje některé `\text{…}` na řádku znak `$`?
    fn text_contains_dollar(line: &str) -> bool {
        let mut rest = line;
        while let Some(start) = rest.find("\\text{") {
            let after = &rest[start + "\\text{".len()..];
            let mut depth = 1;
            let mut end = after.len();
            for (i, c) in after.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if after[..end].contains('$') {
                return true;
            }
            rest = &after[end..];
        }
        false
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
        // Blok ```math uvnitř <details> GitHub nevykreslí, ukáže ho jako kód. V řešeních se
        // samostatný vzorec píše jako odstavec $`\displaystyle …`$.
        let mut in_details = false;
        for line in source.lines() {
            if line.contains("<details") {
                in_details = true;
            }
            if line.contains("</details>") {
                in_details = false;
            }
            if in_details && line.trim_start().starts_with("```math") {
                found.push("blok ```math uvnitř <details> (piš $`\\displaystyle …`$)".to_owned());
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
        // Vnořený vzorec $…$ uvnitř \text{…} v bloku ```math.
        let mut in_fence = false;
        for line in source.lines() {
            let stripped = line.trim_start().trim_start_matches(['>', ' ']);
            if stripped.starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence && text_contains_dollar(line) {
                found.push(format!("vzorec $…$ uvnitř \\text{{…}}: {}", line.trim()));
            }
        }
        // Vzorec v nadpisu: GitHub z něj udělá nečitelnou kotvu a v osnově ukáže syrový TeX.
        // Svislítko uvnitř vzorce v řádku tabulky: GitHub ho vezme jako hranici buňky.
        for line in text_outside_fences(source).lines() {
            if line.starts_with('#') && line.contains('$') {
                found.push(format!("vzorec v nadpisu: {line}"));
            }
            if line.trim_start().starts_with('|') {
                let mut rest = line;
                while let Some(start) = rest.find("$`") {
                    let inner = &rest[start + 2..];
                    let Some(end) = inner.find("`$") else { break };
                    if inner[..end].contains('|') {
                        found.push(format!(
                            "svislítko ve vzorci v tabulce (použij \\lvert, \\rvert, \\mid): {line}"
                        ));
                    }
                    rest = &inner[end + 2..];
                }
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
        assert_eq!(problems("```math\nx \\text{(pro $x$)}\n```\n").len(), 1);
        assert!(problems("```math\nx \\ (x\\ \\text{je kladné})\n```\n").is_empty());
        assert_eq!(
            problems("<details><summary>Ř</summary>\n\n```math\nx\n```\n\n</details>\n").len(),
            1
        );
        assert!(
            problems("<details><summary>Ř</summary>\n\n$`\\displaystyle x`$\n\n</details>\n")
                .is_empty()
        );
        assert_eq!(problems("## 1.2 $`x^2`$\n").len(), 1);
        assert!(problems("## 1.2 Nadpis\n").is_empty());
        assert_eq!(problems("| a | $`|x|`$ |\n").len(), 1);
        assert!(problems("| a | $`\\lvert x \\rvert`$ |\n").is_empty());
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
