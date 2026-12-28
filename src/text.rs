// ! Both platforms build a category's address the same way: apostrophes
// dropped ("Assassin's Creed" is assassins-creed), accented letters written
// plainly ("Pokémon" is pokemon), any other run of symbols one dash.
pub fn category_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut dash = false;

    for ch in name.chars() {
        if matches!(ch, '\'' | '\u{2019}') {
            continue;
        }

        let ch = fold_accent(ch);

        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !slug.is_empty() {
            slug.push('-');
            dash = true;
        }
    }

    slug.trim_end_matches('-').to_owned()
}

fn fold_accent(ch: char) -> char {
    match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => ch,
    }
}

// ! Exports open as-is in a spreadsheet: UTF-8 BOM, CRLF endings, RFC 4180
// escaping (a value touching a comma, quote or line break is quoted, with any
// quote inside doubled). A value starting with a formula prefix (titles and
// campaign names are set by others) is quoted with a leading `'` guard too,
// per https://owasp.org/www-community/attacks/CSV_Injection, also behind
// leading spaces, which a spreadsheet may trim on import.
pub const CSV_BOM: char = '\u{feff}';

pub fn push_csv_row<'a>(csv: &mut String, fields: impl IntoIterator<Item = &'a str>) {
    for (index, value) in fields.into_iter().enumerate() {
        if index > 0 {
            csv.push(',');
        }

        let formula = value.trim_start().starts_with(['=', '+', '-', '@']);
        let guarded = formula || value.starts_with(['\t', '\r']);

        if guarded || value.contains(['"', ',', '\n', '\r']) {
            csv.push('"');

            if guarded {
                csv.push('\'');
            }

            csv.push_str(&value.replace('"', "\"\""));
            csv.push('"');
        } else {
            csv.push_str(value);
        }
    }

    csv.push_str("\r\n");
}
