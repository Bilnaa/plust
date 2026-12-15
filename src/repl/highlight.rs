use crate::token::keyword;

// Couleurs ANSI de base : inutile d'ajouter une crate pour quatre couleurs.
// Les séquences sont invisibles à l'affichage, donc la largeur de la ligne est conservée
// (rustyline exige que le texte coloré ait la même largeur que le texte d'origine).
const RESET: &str = "\x1b[0m";
const KEYWORD_COLOR: &str = "\x1b[35m"; // magenta
const LITERAL_COLOR: &str = "\x1b[33m"; // jaune
const COMMENT_COLOR: &str = "\x1b[90m"; // gris

// Recolore une ligne en cours de frappe. Contrairement au lexer, on ne refuse jamais
// l'entrée : une ligne à moitié tapée (guillemet ouvert, accolade manquante) doit rester
// lisible, donc on colorie au fil des caractères et on s'arrête où on peut.
pub fn colorize(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut colored = String::new();
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];

        if current == '/' && chars.get(index + 1) == Some(&'/') {
            paint(&mut colored, COMMENT_COLOR, &chars[index..]);
            break;
        }

        if current == '"' {
            let start = index;
            index += 1;
            while index < chars.len() && chars[index] != '"' {
                index += 1;
            }
            if index < chars.len() {
                index += 1; // guillemet fermant
            }
            paint(&mut colored, LITERAL_COLOR, &chars[start..index]);
            continue;
        }

        if current.is_ascii_digit() {
            let start = index;
            while index < chars.len() && (chars[index].is_ascii_digit() || chars[index] == '.') {
                index += 1;
            }
            paint(&mut colored, LITERAL_COLOR, &chars[start..index]);
            continue;
        }

        if current.is_alphabetic() || current == '_' {
            let start = index;
            while index < chars.len() && (chars[index].is_alphanumeric() || chars[index] == '_') {
                index += 1;
            }
            let word: String = chars[start..index].iter().collect();
            if keyword(&word).is_some() {
                paint(&mut colored, KEYWORD_COLOR, &chars[start..index]);
            } else {
                colored.push_str(&word);
            }
            continue;
        }

        colored.push(current);
        index += 1;
    }

    colored
}

// Écrit `chars` entre la couleur donnée et le reset.
fn paint(colored: &mut String, color: &str, chars: &[char]) {
    colored.push_str(color);
    colored.extend(chars);
    colored.push_str(RESET);
}
