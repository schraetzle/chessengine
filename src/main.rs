fn main() {
    const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut board: Board = Board::new();
    board.from_fen(START_FEN);
    board.print_board();
}

struct Board {
    board: [[Option<Piece>; 8]; 8],
}

#[derive(Copy, Clone)]
struct Piece {
    color: bool,
    piece_type: char,
}

impl Piece {
    pub fn from_color_and_type(color: bool, piece_type: char) -> Piece {
        Piece {
            color: color,
            piece_type: piece_type
        }
    }
}

impl Board {
    pub fn new() -> Board {
        Board {
            board: [[None; 8]; 8],
        }
    }

    pub fn from_fen(&mut self, fen: &str) {
        self.board = [[None; 8]; 8];
        let parts: Vec<&str> = fen.split(' ').collect();
        let pieces: &str = parts[0];
        let rows: Vec<&str> = pieces.split('/').collect();
        
        for (row_idx, row) in rows.iter().enumerate() {
            let mut col_idx: usize = 0;
            for character in row.chars() {
                if let Some(empty_squares) = character.to_digit(10) {
                    col_idx += empty_squares as usize;
                } else {
                    let figure = Piece::from_color_and_type(character.is_uppercase(), character.to_ascii_lowercase());
                    self.board[row_idx][col_idx] = Some(figure);
                    col_idx += 1;
                }
            }
        }
    }

    pub fn print_board(&self) {
        for row in self.board {
            for square in row {
                if let Some(piece) = square {
                    let symbol: char = if piece.color {
                        piece.piece_type.to_ascii_uppercase()
                    } else {
                        piece.piece_type
                    };
                    print!("{symbol}");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }

    pub fn is_square_free(&self, square: (usize, usize), col: bool) -> bool {
        if let Some(piece) = self.board[square.0][square.1] {
            return piece.color != col;
        }
        true
    }

    pub fn move_piece(&mut self, from: (usize, usize), to: (usize, usize)) {
        if let Some(piece) = self.board[from.0][from.1] {
            self.board[to.0][to.1] = Some(piece);
        }
        self.board[from.0][from.1] = None;
    }

    pub fn in_board(&self, square: (isize, isize)) -> bool {
        square.0 < 8 && square.1 < 8 && square.0 >= 0 && square.1 >= 0
    }

    pub fn generate_sliding_moves(&self, start_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[start_square.0][start_square.1] {
            let my_col: bool = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];

            let dirs: Vec<(isize, isize)> = match start_piece.piece_type {
                'r' => vec![(-1isize, 0), (0, 1), (1, 0), (0, -1isize)],
                'b' => vec![(-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)],
                'q' => vec![(-1isize, 0), (0, 1), (1, 0), (0, -1isize), (-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)],
                _ => vec![],
            };

            for dir in dirs {
                for dist in 1..8 {
                    let nrow = start_square.0 as isize + dist * dir.0;
                    let ncol = start_square.1 as isize + dist * dir.1;
                    if self.in_board((nrow, ncol)) {
                        if let Some(piece) = self.board[nrow as usize][ncol as usize] {
                            if piece.color == my_col { break; } else { 
                                moves.push([(start_square.0, start_square.1), (nrow as usize, ncol as usize)]); 
                                break;
                            }
                        } else {
                            moves.push([(start_square.0, start_square.1), (nrow as usize, ncol as usize)]);
                        }
                    } else { break; }
                }
            }
            return Some(moves);
        }
        None
    }

    pub fn generate_knight_moves(&self, start_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[start_square.0][start_square.1] {
            let my_col = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];
            let offsets = [(2, 1), (1, 2)];
            let faktors = [(1, 1), (-1isize, 1), (1, -1isize), (-1isize, -1isize)];
            
            for offset in offsets {
                for faktor in faktors {
                    let nrow = start_square.0 as isize + offset.0 as isize * faktor.0;
                    let ncol = start_square.1 as isize + offset.1 as isize * faktor.1;
                    
                    if self.in_board((nrow, ncol)) {
                        if self.is_square_free((nrow as usize, ncol as usize), my_col) {
                            moves.push([(start_square.0, start_square.1), (nrow as usize, ncol as usize)]);
                        }
                    }
                }
            }
            return Some(moves);
        }
        None
    }

    pub fn generate_king_moves(&self, start_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[start_square.0][start_square.1] {
            let my_col: bool = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];

            for dir in [(-1isize, 0), (0, 1), (1, 0), (0, -1isize), (-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)] {
                let nrow = start_square.0 as isize + dir.0;
                let ncol = start_square.1 as isize + dir.1;
                if self.in_board((nrow, ncol)) {
                    if self.is_square_free((nrow as usize, ncol as usize), my_col) {
                        moves.push([(start_square.0, start_square.1), (nrow as usize, ncol as usize)]);
                    }
                }
            }
            return Some(moves);
        }
        None
    }

    pub fn generate_pawn_moves(&self, start_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[start_square.0][start_square.1] {
            let my_col = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];
        }
        // todo
        Some(vec![[(4, 5), (5, 5)], [(6, 6), (7, 7)]])
    }

    pub fn generate_pseudo_moves(&self, color: bool) -> Option<Vec<[(usize, usize); 2]>> {
        let mut moves: Vec<[(usize, usize); 2]> = vec![];
        for (row_idx, row) in self.board.iter().enumerate() {
            for (col_idx, square) in row.iter().enumerate() {
                if let Some(piece) = square {
                    if piece.color != color { continue; }
                    let piece_moves = match piece.piece_type {
                            'r' | 'b' | 'q' => self.generate_sliding_moves((row_idx, col_idx)),
                            'k' => self.generate_king_moves((row_idx, col_idx)),
                            'n' => self.generate_knight_moves((row_idx, col_idx)),
                            'p' => self.generate_pawn_moves((row_idx, col_idx)),
                            _ => None
                    };
                    if let Some(piece_moves) = piece_moves { moves.extend(piece_moves); }
                }
            }
        }
        if !moves.is_empty() { Some(moves) } else { None }
    }
}