fn main() {
    const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut board = Board::new();
    board.from_fen(START_FEN);
}

#[derive(Copy, Clone)]
struct Piece {
    color: bool,
    piece_type: char,
}

impl Piece {
     fn from_color_and_type(color: bool, piece_type: char) -> Piece {
        Piece {
            color: color,
            piece_type: piece_type
        }
    }
}

#[derive(Clone)]
struct Board {
    board: [[Option<Piece>; 8]; 8],
    move_stack: Vec<[(usize, usize); 2]>,
    turn: bool,
}

impl Board {
     fn new() -> Board {
        Board {
            board: [[None; 8]; 8],
            move_stack: vec![],
            turn: true,
        }
    }

     fn from_fen(&mut self, fen: &str) {
        self.board = [[None; 8]; 8];
        let parts: Vec<&str> = fen.split(' ').collect();
        self.turn = parts[1] == "w";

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

     fn print_board(&self) {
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

    fn is_square_free(&self, square: (usize, usize)) -> bool {
        self.board[square.0][square.1].is_none()
    }

    fn is_enemy_on_square(&self, square: (usize, usize), col: bool) -> bool {
        if let Some(piece) = self.board[square.0][square.1] {
            return piece.color != col;
        }
        false
    }

    fn in_board(&self, square: (isize, isize)) -> bool {
        square.0 < 8 && square.1 < 8 && square.0 >= 0 && square.1 >= 0
    }

    fn in_check(&self, color: bool) -> bool {
        let mut king_square: Option<(usize, usize)> = None;
        for (row_idx, row) in self.board.iter().enumerate() {
            for (col_idx, square) in row.iter().enumerate() {
                if let Some(piece) = square {
                    if piece.color == color && piece.piece_type == 'k' {
                        king_square = Some((row_idx, col_idx));
                    }
                }
            }
        }

        if let Some(king_square) = king_square {
            for m in self.generate_pseudo_moves(!color).unwrap_or_default() {
                if m[1] == king_square { return true; }
            }
        }
        false
    }

    fn add_move_to_moves(&self, moves: &mut Vec<[(usize, usize); 2]>, from_square: (usize, usize), to_square: (isize, isize), my_color: bool) {
        if self.in_board((to_square.0, to_square.1)) {
            if self.is_square_free((to_square.0 as usize, to_square.1 as usize)) || self.is_enemy_on_square((to_square.0 as usize, to_square.1 as usize), my_color) {
                moves.push([(from_square.0, from_square.1), (to_square.0 as usize, to_square.1 as usize)]);
            }
        }
    }

    fn do_move(&mut self, from: (usize, usize), to: (usize, usize)) {
        self.board[to.0][to.1] = self.board[from.0][from.1];
        self.board[from.0][from.1] = None;
        self.move_stack.push([from, to]);
        self.turn = !self.turn;
    }

    fn undo_move(&mut self) {
        if let Some(last_move) = self.move_stack.pop() {
            self.board[last_move[0].0][last_move[0].1] = self.board[last_move[1].0][last_move[1].1];
            self.board[last_move[1].0][last_move[1].1] = None;
            self.turn = !self.turn;
        }
    }

    fn generate_sliding_moves(&self, from_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[from_square.0][from_square.1] {
            let my_color: bool = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];

            let dirs: Vec<(isize, isize)> = match start_piece.piece_type {
                'r' => vec![(-1isize, 0), (0, 1), (1, 0), (0, -1isize)],
                'b' => vec![(-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)],
                'q' => vec![(-1isize, 0), (0, 1), (1, 0), (0, -1isize), (-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)],
                _ => vec![],
            };

            for dir in dirs {
                for dist in 1..8 {
                    let nrow = from_square.0 as isize + dist * dir.0;
                    let ncol = from_square.1 as isize + dist * dir.1;
                    if self.in_board((nrow, ncol)) {
                        if let Some(piece) = self.board[nrow as usize][ncol as usize] {
                            if piece.color == my_color { break; } else { 
                                moves.push([(from_square.0, from_square.1), (nrow as usize, ncol as usize)]); 
                                break;
                            }
                        } else {
                            moves.push([(from_square.0, from_square.1), (nrow as usize, ncol as usize)]);
                        }
                    } else { break; }
                }
            }
            return Some(moves);
        }
        None
    }

    fn generate_knight_moves(&self, from_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[from_square.0][from_square.1] {
            let my_color = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];
            let offsets = [(2, 1), (1, 2)];
            let faktors = [(1, 1), (-1isize, 1), (1, -1isize), (-1isize, -1isize)];
            
            for offset in offsets {
                for faktor in faktors {
                    let nrow = from_square.0 as isize + offset.0 as isize * faktor.0;
                    let ncol = from_square.1 as isize + offset.1 as isize * faktor.1;
                    
                    self.add_move_to_moves(&mut moves, from_square, (nrow, ncol), my_color);
                }
            }
            return Some(moves);
        }
        None
    }

    fn generate_king_moves(&self, from_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[from_square.0][from_square.1] {
            let my_color: bool = start_piece.color;
            let mut moves: Vec<[(usize, usize); 2]> = vec![];

            for dir in [(-1isize, 0), (0, 1), (1, 0), (0, -1isize), (-1isize, -1isize), (-1isize, 1), (1, 1), (1, -1isize)] {
                let nrow = from_square.0 as isize + dir.0;
                let ncol = from_square.1 as isize + dir.1;
                
                self.add_move_to_moves(&mut moves, from_square, (nrow, ncol), my_color);
            }
            return Some(moves);
        }
        None
    }

    fn generate_pawn_moves(&self, from_square: (usize, usize)) -> Option<Vec<[(usize, usize); 2]>> {
        if let Some(start_piece) = self.board[from_square.0][from_square.1] {
            let my_color = start_piece.color;
            let dir: (isize, isize) = if my_color { (-1, 0) } else { (1, 0) };
            let mut moves: Vec<[(usize, usize); 2]> = vec![];

            // one step forward
            let nrow = from_square.0 as isize + dir.0;
            let ncol = from_square.1 as isize + dir.1;
            let mut step1_free = false;
            if self.in_board((nrow, ncol)) {
                let target = (nrow as usize, ncol as usize);
                if self.is_square_free(target) {
                    moves.push([from_square, target]);
                    step1_free = true;
                }
            }

            // capture diagonal
            for col_offset in [-1isize, 1isize] {
                let drow = from_square.0 as isize + dir.0;
                let dcol = from_square.1 as isize + col_offset;
                if self.in_board((drow, dcol)) {
                    let target = (drow as usize, dcol as usize);
                    if self.is_enemy_on_square(target, my_color) {
                        moves.push([from_square, target]);
                    }
                }
            }

            // move 2 steps forward
            if step1_free {
                let start_row = if my_color { 6 } else { 1 };
                if from_square.0 == start_row {
                    let nrow2 = from_square.0 as isize + dir.0 * 2;
                    let ncol2 = from_square.1 as isize + dir.1;
                    if self.in_board((nrow2, ncol2)) {
                        let target2 = (nrow2 as usize, ncol2 as usize);
                        if self.is_square_free(target2) {
                            moves.push([from_square, target2]);
                        }
                    }
                }
            }

            return Some(moves);
        }
        None
    }

    fn generate_pseudo_moves(&self, color: bool) -> Option<Vec<[(usize, usize); 2]>> {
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

    fn generate_legal_moves(&self, color: bool) -> Vec<[(usize, usize); 2]> {
        let pseudo_moves = self.generate_pseudo_moves(color).unwrap_or_default();
        let mut legal_moves: Vec<[(usize, usize); 2]> = vec![];

        for m in pseudo_moves {
            let mut test_board = self.clone();
            test_board.do_move(m[0], m[1]);
            if !test_board.in_check(color) {
                legal_moves.push(m)
            }
        }
        legal_moves
    }
}