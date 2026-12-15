use super::{Cell, GameError};

// Plateau générique sur le contenu des cases (`None` = case vide).
// Contrat hors limites : `get`, `set` et `top` renvoient `Err(GameError)` avec la position
// tentée ; les prédicats (`inside`, `is_column_full`, `aligned`) renvoient simplement `false`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board<T> {
    height: usize,
    width: usize,
    // Stockage linéaire ligne par ligne : index = row * width + column.
    cells: Vec<Option<T>>,
}

// Plafond explicite : `try_reserve_exact` ne suffit pas sur macOS où l'overcommit laisse réserver
// puis remplir un plateau de plusieurs gigaoctets (swap) au lieu d'échouer proprement.
pub const MAX_CELLS: usize = 1_000_000;

impl<T> Board<T> {
    pub fn new(height: usize, width: usize) -> Result<Self, GameError> {
        if height == 0 || width == 0 {
            return Err(GameError::new(format!(
                "Invalid board dimensions: {height}x{width} (height and width must be > 0)."
            )));
        }

        let size = height.checked_mul(width).ok_or_else(|| {
            GameError::new(format!(
                "Board dimensions too large: {height}x{width} (integer overflow)."
            ))
        })?;

        if size > MAX_CELLS {
            return Err(GameError::new(format!(
                "Board dimensions too large: {height}x{width} ({size} cells, maximum {MAX_CELLS})."
            )));
        }

        let mut cells = Vec::new();
        cells.try_reserve_exact(size).map_err(|_| {
            GameError::new(format!(
                "Board dimensions too large: {height}x{width} (insufficient memory)."
            ))
        })?;
        cells.resize_with(size, || None);

        Ok(Board {
            height,
            width,
            cells,
        })
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn inside(&self, row: usize, column: usize) -> bool {
        row < self.height && column < self.width
    }

    pub fn get(&self, row: usize, column: usize) -> Result<Option<&T>, GameError> {
        self.check_inside(row, column)?;
        Ok(self.cells[self.index(row, column)].as_ref())
    }

    // `None` vide la case. À l'intégration (#5/#8), l'évaluateur devra mapper `Value::Null`
    // vers `None` (jamais `Some(Value::Null)`), sinon `aligned`/`is_full` compteraient des
    // `null` comme des pièces identiques.
    pub fn set(&mut self, row: usize, column: usize, value: Option<T>) -> Result<(), GameError> {
        self.check_inside(row, column)?;
        let idx = self.index(row, column);
        self.cells[idx] = value;
        Ok(())
    }

    // Renvoie la case occupée la plus haute de la colonne (indice de ligne le plus petit).
    pub fn top(&self, column: usize) -> Result<Option<Cell>, GameError> {
        if column >= self.width {
            return Err(GameError::new(format!(
                "Column out of bounds: {column} (width {}).",
                self.width
            )));
        }

        for row in 0..self.height {
            if self.cells[self.index(row, column)].is_some() {
                return Ok(Some(Cell::new(row, column)));
            }
        }
        Ok(None)
    }

    pub fn is_full(&self) -> bool {
        self.cells.iter().all(Option::is_some)
    }

    pub fn is_column_full(&self, column: usize) -> bool {
        if column >= self.width {
            return false;
        }
        (0..self.height).all(|row| self.cells[self.index(row, column)].is_some())
    }

    // Rendu terminal bordé : `+---+---+`, lignes `| X | O | . |`, case vide = `.`.
    // Adapte la largeur des colonnes si une pièce dépasse 1 caractère, sans altérer le format
    // standard `+---+---+` / `| X | O | . |` pour des symboles d'un caractère.
    pub fn render(&self, cell: impl Fn(&T) -> String) -> String {
        let rendered: Vec<String> = self
            .cells
            .iter()
            .map(|slot| match slot {
                Some(value) => cell(value),
                None => String::from("."),
            })
            .collect();

        let col_width = rendered
            .iter()
            .map(|text| text.chars().count())
            .max()
            .unwrap_or(1)
            .max(1);

        let segment = "-".repeat(col_width + 2);
        let mut separator = String::with_capacity(self.width * (col_width + 3) + 1);
        separator.push('+');
        for _ in 0..self.width {
            separator.push_str(&segment);
            separator.push('+');
        }

        // Largeur de la colonne des labels de ligne (le plus grand numéro de ligne).
        let label_width = self.height.saturating_sub(1).to_string().len().max(1);
        let indent = " ".repeat(label_width + 1);

        // En-tête : numéros de colonne alignés au-dessus de chaque case.
        let mut header = " ".repeat(label_width + 3);
        for col in 0..self.width {
            let num = col.to_string();
            header.push_str(&num);
            header.push_str(&" ".repeat((col_width + 3).saturating_sub(num.len())));
        }
        header.truncate(header.trim_end().len());

        let mut lines = Vec::with_capacity(self.height * 2 + 2);
        lines.push(header);
        lines.push(format!("{indent}{separator}"));
        for row in 0..self.height {
            let mut line = String::from("|");
            for col in 0..self.width {
                let text = &rendered[self.index(row, col)];
                let pad = col_width.saturating_sub(text.chars().count());
                line.push(' ');
                line.push_str(text);
                for _ in 0..pad {
                    line.push(' ');
                }
                line.push_str(" |");
            }
            lines.push(format!("{row:>label_width$} {line}"));
            lines.push(format!("{indent}{separator}"));
        }

        lines.join("\n")
    }

    fn index(&self, row: usize, column: usize) -> usize {
        row * self.width + column
    }

    fn check_inside(&self, row: usize, column: usize) -> Result<(), GameError> {
        if self.inside(row, column) {
            Ok(())
        } else {
            Err(GameError::new(format!(
                "Cell out of bounds: ({row}, {column}) for a {}x{} board.",
                self.height, self.width
            )))
        }
    }
}

impl<T: PartialEq> Board<T> {
    // Vrai si au moins `n` pièces identiques sont alignées en passant par `cell`
    // (ligne, colonne, diagonale NO-SE ou diagonale SO-NE). `n <= 1` renvoie toujours `false`.
    pub fn aligned(&self, cell: &Cell, n: usize) -> bool {
        if n <= 1 || !self.inside(cell.row, cell.column) {
            return false;
        }

        let Some(target) = self.cells[self.index(cell.row, cell.column)].as_ref() else {
            return false;
        };

        const AXES: [(isize, isize); 4] = [
            (0, 1),  // ligne
            (1, 0),  // colonne
            (1, 1),  // diagonale NO-SE
            (1, -1), // diagonale SO-NE
        ];

        AXES.iter().any(|&(dr, dc)| {
            let count = 1
                + self.count_direction(cell, dr, dc, target)
                + self.count_direction(cell, -dr, -dc, target);
            count >= n
        })
    }

    fn count_direction(&self, origin: &Cell, dr: isize, dc: isize, target: &T) -> usize {
        let mut count = 0;
        let mut row = origin.row;
        let mut col = origin.column;

        while let (Some(nr), Some(nc)) = (row.checked_add_signed(dr), col.checked_add_signed(dc)) {
            if !self.inside(nr, nc) {
                break;
            }
            if self.cells[self.index(nr, nc)].as_ref() != Some(target) {
                break;
            }
            count += 1;
            row = nr;
            col = nc;
        }

        count
    }
}

#[cfg(test)]
mod tests;
