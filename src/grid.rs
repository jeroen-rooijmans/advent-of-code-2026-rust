//! A rectangle of cells addressed by [`Point`]: [`Grid`].
//!
//! ```
//! use aoc::grid::Grid;
//! use aoc::point::Point;
//!
//! let grid = Grid::parse("#..\n.#.");
//! assert_eq!((grid.width(), grid.height()), (3, 2));
//! assert_eq!(grid[Point::new(1, 1)], b'#');
//! assert_eq!(grid.get(Point::new(3, 0)), None);
//!
//! let walls: Vec<Point> = grid.positions(&b'#').collect();
//! assert_eq!(walls, [Point::new(0, 0), Point::new(1, 1)]);
//! ```
//!
//! Cells live in one row-major `Vec`, so a lookup is an index computation:
//! no hashing and no cloning.

use std::fmt::{self, Write as _};
use std::ops::{Index, IndexMut};

use crate::parse::FromByte;
use crate::point::Point;

/// A `width` × `height` rectangle of `T`s. Point `(0, 0)` is the top-left
/// cell, `x` grows to the right and `y` grows down.
///
/// Iteration goes in reading order: row by row, left to right.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl Grid<u8> {
    /// One cell per byte, one row per line. A final newline is ignored.
    ///
    /// # Panics
    ///
    /// When the lines differ in length.
    #[track_caller]
    pub fn parse(input: &str) -> Self {
        Self::parse_with(input, |byte| byte)
    }
}

impl<T> Grid<T> {
    /// Like [`parse`](Grid::parse), with each byte turned into a cell by
    /// `cell`.
    ///
    /// ```
    /// use aoc::grid::Grid;
    ///
    /// let trees = Grid::parse_with("#.\n.#", |byte| byte == b'#');
    /// assert_eq!(trees.iter().filter(|&(_, &tree)| tree).count(), 2);
    /// ```
    ///
    /// # Panics
    ///
    /// When the lines differ in length.
    #[track_caller]
    pub fn parse_with(input: &str, mut cell: impl FnMut(u8) -> T) -> Self {
        Self::try_parse_with(input, |byte| Some(cell(byte)))
            .unwrap_or_else(|| unreachable!("every byte was turned into a cell"))
    }

    /// Like [`parse`](Grid::parse), with each byte read as a `T`, or `None`
    /// when any byte is not one, so a part returning `Option` can use `?`.
    ///
    /// ```
    /// use aoc::grid::Grid;
    /// use aoc::parse::FromByte;
    ///
    /// #[derive(Debug, PartialEq)]
    /// enum Cell {
    ///     Open,
    ///     Wall,
    /// }
    ///
    /// impl FromByte for Cell {
    ///     fn from_byte(byte: u8) -> Option<Self> {
    ///         match byte {
    ///             b'.' => Some(Self::Open),
    ///             b'#' => Some(Self::Wall),
    ///             _ => None,
    ///         }
    ///     }
    /// }
    ///
    /// let grid = Grid::<Cell>::parse_symbols("#.\n.#").unwrap();
    /// assert_eq!(grid.find(&Cell::Open), Some(aoc::point::Point::new(1, 0)));
    /// assert_eq!(Grid::<Cell>::parse_symbols("#?"), None);
    /// ```
    ///
    /// # Panics
    ///
    /// When the lines differ in length.
    #[track_caller]
    pub fn parse_symbols(input: &str) -> Option<Self>
    where
        T: FromByte,
    {
        Self::try_parse_with(input, T::from_byte)
    }

    #[track_caller]
    fn try_parse_with(input: &str, mut cell: impl FnMut(u8) -> Option<T>) -> Option<Self> {
        let mut width = None;
        let mut height = 0;
        let mut cells = Vec::with_capacity(input.len());
        for line in input.lines() {
            let first = *width.get_or_insert(line.len());
            assert!(
                line.len() == first,
                "grid line {} has {} cells, but line 1 has {first}",
                height + 1,
                line.len(),
            );
            for byte in line.bytes() {
                cells.push(cell(byte)?);
            }
            height += 1;
        }
        Some(Self {
            width: width.unwrap_or(0),
            height,
            cells,
        })
    }

    /// A `width` × `height` grid with every cell set to `fill`.
    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }

    /// A grid of this size with every cell set to `fill`, for visited sets
    /// and distance maps.
    ///
    /// ```
    /// use aoc::grid::Grid;
    ///
    /// let map = Grid::parse("...\n...");
    /// let visited = map.same_size(false);
    /// assert_eq!((visited.width(), visited.height()), (3, 2));
    /// ```
    pub fn same_size<U: Clone>(&self, fill: U) -> Grid<U> {
        Grid::new(self.width, self.height, fill)
    }

    /// A grid of this size with each cell turned into a `U` by `f`.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    /// Builds a grid by asking `cell` for the value at each point, in reading
    /// order.
    fn from_fn(width: usize, height: usize, cell: impl FnMut(Point) -> T) -> Self {
        Self {
            width,
            height,
            cells: points(width, height).map(cell).collect(),
        }
    }

    /// The number of columns.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The number of rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Whether `p` lies inside the grid.
    pub fn contains(&self, p: Point) -> bool {
        in_bounds(p, self.width, self.height)
    }

    /// The cell at `p`, or `None` outside the grid.
    pub fn get(&self, p: Point) -> Option<&T> {
        self.offset(p).map(|i| &self.cells[i])
    }

    /// The cell at `p`, or `None` outside the grid.
    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        self.offset(p).map(|i| &mut self.cells[i])
    }

    /// Row `y`, left to right.
    ///
    /// # Panics
    ///
    /// When `y` is not below [`height`](Grid::height).
    #[track_caller]
    pub fn row(&self, y: usize) -> &[T] {
        assert!(
            y < self.height,
            "row {y} is outside the {}x{} grid",
            self.width,
            self.height,
        );
        &self.cells[y * self.width..(y + 1) * self.width]
    }

    /// Every row, top to bottom.
    pub fn rows(&self) -> impl DoubleEndedIterator<Item = &[T]> + ExactSizeIterator {
        (0..self.height).map(|y| self.row(y))
    }

    /// Every point in the grid, in reading order.
    ///
    /// The iterator does not borrow the grid, so cells can be changed while
    /// walking it:
    ///
    /// ```
    /// use aoc::grid::Grid;
    ///
    /// let mut grid = Grid::new(3, 2, 0);
    /// for p in grid.points() {
    ///     grid[p] = p.x + p.y;
    /// }
    /// assert_eq!(grid.row(1), [1, 2, 3]);
    /// ```
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        points(self.width, self.height)
    }

    /// Every cell with its point, in reading order.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(&self.cells)
    }

    /// Every cell with its point, in reading order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Point, &mut T)> {
        self.points().zip(&mut self.cells)
    }

    /// The first point, in reading order, whose cell equals `value`.
    pub fn find(&self, value: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.positions(value).next()
    }

    /// Every point whose cell equals `value`, in reading order.
    pub fn positions(&self, value: &T) -> impl Iterator<Item = Point>
    where
        T: PartialEq,
    {
        self.iter()
            .filter(move |&(_, cell)| cell == value)
            .map(|(p, _)| p)
    }

    /// The up to four orthogonal neighbours of `p` that lie inside the grid,
    /// clockwise from up. Like [`points`](Grid::points), the iterator does
    /// not borrow the grid.
    pub fn neighbours4(&self, p: Point) -> impl Iterator<Item = Point> + use<T> {
        self.neighbours(p, Point::ORTHOGONAL)
    }

    /// The up to eight neighbours of `p`, diagonals included, that lie inside
    /// the grid, clockwise from up. Like [`points`](Grid::points), the
    /// iterator does not borrow the grid.
    pub fn neighbours8(&self, p: Point) -> impl Iterator<Item = Point> + use<T> {
        self.neighbours(p, Point::ALL)
    }

    fn neighbours<const N: usize>(
        &self,
        p: Point,
        steps: [Point; N],
    ) -> impl Iterator<Item = Point> + use<T, N> {
        let (width, height) = (self.width, self.height);
        steps
            .into_iter()
            .map(move |step| p + step)
            .filter(move |&q| in_bounds(q, width, height))
    }

    /// Rows become columns: the cell at `(x, y)` moves to `(y, x)`.
    #[must_use]
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        Self::from_fn(self.height, self.width, |p| {
            self[Point::new(p.y, p.x)].clone()
        })
    }

    /// The grid turned a quarter clockwise: the left column becomes the top
    /// row.
    #[must_use]
    pub fn rotate_cw(&self) -> Self
    where
        T: Clone,
    {
        let bottom = self.height as i32 - 1;
        Self::from_fn(self.height, self.width, |p| {
            self[Point::new(p.y, bottom - p.x)].clone()
        })
    }

    /// The grid mirrored left to right: each row reversed.
    #[must_use]
    pub fn flip_horizontal(&self) -> Self
    where
        T: Clone,
    {
        let right = self.width as i32 - 1;
        Self::from_fn(self.width, self.height, |p| {
            self[Point::new(right - p.x, p.y)].clone()
        })
    }

    /// The grid mirrored top to bottom: the row order reversed.
    #[must_use]
    pub fn flip_vertical(&self) -> Self
    where
        T: Clone,
    {
        let bottom = self.height as i32 - 1;
        Self::from_fn(self.width, self.height, |p| {
            self[Point::new(p.x, bottom - p.y)].clone()
        })
    }

    fn offset(&self, p: Point) -> Option<usize> {
        self.contains(p)
            .then(|| p.y as usize * self.width + p.x as usize)
    }

    #[cold]
    #[track_caller]
    fn outside(&self, p: Point) -> ! {
        panic!("{p} is outside the {}x{} grid", self.width, self.height)
    }

    /// Writes one character per cell, rows separated by newlines, with no
    /// newline after the last row.
    fn render(&self, f: &mut fmt::Formatter<'_>, char_of: impl Fn(&T) -> char) -> fmt::Result {
        for (y, row) in self.rows().enumerate() {
            if y > 0 {
                f.write_char('\n')?;
            }
            for cell in row {
                f.write_char(char_of(cell))?;
            }
        }
        Ok(())
    }
}

/// Every point of a `width` × `height` rectangle, in reading order.
fn points(width: usize, height: usize) -> impl Iterator<Item = Point> {
    (0..height).flat_map(move |y| (0..width).map(move |x| Point::new(x as i32, y as i32)))
}

/// Whether `p` lies in a `width` × `height` rectangle at the origin. A
/// negative coordinate turns into a huge `usize`, so one comparison per axis
/// is enough.
fn in_bounds(p: Point, width: usize, height: usize) -> bool {
    (p.x as usize) < width && (p.y as usize) < height
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    /// # Panics
    ///
    /// When `p` lies outside the grid.
    #[track_caller]
    fn index(&self, p: Point) -> &T {
        match self.offset(p) {
            Some(i) => &self.cells[i],
            None => self.outside(p),
        }
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    /// # Panics
    ///
    /// When `p` lies outside the grid.
    #[track_caller]
    fn index_mut(&mut self, p: Point) -> &mut T {
        match self.offset(p) {
            Some(i) => &mut self.cells[i],
            None => self.outside(p),
        }
    }
}

/// Prints each byte as a character, one line per row.
impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, |&byte| char::from(byte))
    }
}

/// Prints `#` for `true` and `.` for `false`, one line per row.
impl fmt::Display for Grid<bool> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, |&cell| if cell { '#' } else { '.' })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "abc\ndef\n";

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn parse_reads_rows_and_ignores_final_newline() {
        let grid = Grid::parse(SAMPLE);
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid[p(0, 0)], b'a');
        assert_eq!(grid[p(2, 1)], b'f');
        assert_eq!(grid.row(1), b"def");
        assert_eq!(Grid::parse("ab\r\ncd"), Grid::parse("ab\ncd"));
    }

    #[test]
    fn parse_empty_gives_empty_grid() {
        let grid = Grid::parse("");
        assert_eq!((grid.width(), grid.height()), (0, 0));
        assert_eq!(grid.points().count(), 0);
        assert_eq!(grid.to_string(), "");
    }

    #[test]
    #[should_panic(expected = "grid line 2 has 2 cells, but line 1 has 3")]
    fn parse_rejects_ragged_lines() {
        let _ = Grid::parse("abc\nde\nfgh");
    }

    #[test]
    fn parse_symbols_maps_or_fails() {
        #[derive(Debug, PartialEq)]
        struct Wall;

        impl FromByte for Wall {
            fn from_byte(byte: u8) -> Option<Self> {
                (byte == b'#').then_some(Wall)
            }
        }

        let grid = Grid::<Wall>::parse_symbols("##\n##").unwrap();
        assert_eq!(grid.width(), 2);
        assert_eq!(Grid::<Wall>::parse_symbols("##\n#."), None);
    }

    #[test]
    fn get_and_contains_respect_bounds() {
        let mut grid = Grid::parse(SAMPLE);
        for outside in [p(-1, 0), p(0, -1), p(3, 0), p(0, 2), p(i32::MIN, i32::MAX)] {
            assert!(!grid.contains(outside), "{outside}");
            assert_eq!(grid.get(outside), None);
            assert_eq!(grid.get_mut(outside), None);
        }
        assert_eq!(grid.get(p(1, 1)), Some(&b'e'));
        *grid.get_mut(p(1, 1)).unwrap() = b'E';
        grid[p(0, 1)] = b'D';
        assert_eq!(grid.row(1), b"DEf");
    }

    #[test]
    #[should_panic(expected = "(3, 1) is outside the 3x2 grid")]
    fn index_outside_panics_with_point() {
        let grid = Grid::parse(SAMPLE);
        let _ = grid[p(3, 1)];
    }

    #[test]
    fn new_same_size_and_map() {
        let grid = Grid::new(2, 3, 7u32);
        assert_eq!(grid.rows().len(), 3);
        assert!(grid.iter().all(|(_, &cell)| cell == 7));

        let visited = grid.same_size(false);
        assert_eq!((visited.width(), visited.height()), (2, 3));

        let doubled = Grid::parse(SAMPLE).map(|&byte| u32::from(byte - b'a') * 2);
        assert_eq!(doubled.row(1), [6, 8, 10]);
    }

    #[test]
    fn iteration_is_in_reading_order() {
        let grid = Grid::parse(SAMPLE);
        let points: Vec<Point> = grid.points().collect();
        assert_eq!(
            points,
            [p(0, 0), p(1, 0), p(2, 0), p(0, 1), p(1, 1), p(2, 1)]
        );
        let cells: Vec<u8> = grid.iter().map(|(_, &cell)| cell).collect();
        assert_eq!(cells, b"abcdef");
        assert!(grid.iter().all(|(q, cell)| grid[q] == *cell));
    }

    #[test]
    fn iter_mut_changes_cells() {
        let mut grid = Grid::new(2, 2, 0);
        for (q, cell) in grid.iter_mut() {
            *cell = q.x * 10 + q.y;
        }
        assert_eq!(grid.row(1), [1, 11]);
    }

    #[test]
    fn find_and_positions() {
        let grid = Grid::parse("x.x\n.x.");
        assert_eq!(grid.find(&b'x'), Some(p(0, 0)));
        assert_eq!(grid.find(&b'?'), None);
        let xs: Vec<Point> = grid.positions(&b'x').collect();
        assert_eq!(xs, [p(0, 0), p(2, 0), p(1, 1)]);
    }

    #[test]
    fn neighbours_stay_inside() {
        let grid = Grid::new(3, 3, ());
        assert_eq!(grid.neighbours4(p(1, 1)).count(), 4);
        assert_eq!(grid.neighbours8(p(1, 1)).count(), 8);
        let corner4: Vec<Point> = grid.neighbours4(p(0, 0)).collect();
        assert_eq!(corner4, [p(1, 0), p(0, 1)]);
        let corner8: Vec<Point> = grid.neighbours8(p(2, 2)).collect();
        assert_eq!(corner8, [p(2, 1), p(1, 2), p(1, 1)]);
        assert_eq!(grid.neighbours8(p(4, 4)).count(), 0);
    }

    #[test]
    fn neighbours_do_not_borrow_grid() {
        let mut grid = Grid::new(3, 1, 0);
        for q in grid.neighbours4(p(1, 0)) {
            grid[q] += 1;
        }
        assert_eq!(grid.row(0), [1, 0, 1]);
    }

    #[test]
    fn transforms() {
        let grid = Grid::parse("ab\ncd\nef");
        assert_eq!(grid.transpose().to_string(), "ace\nbdf");
        assert_eq!(grid.rotate_cw().to_string(), "eca\nfdb");
        assert_eq!(grid.flip_horizontal().to_string(), "ba\ndc\nfe");
        assert_eq!(grid.flip_vertical().to_string(), "ef\ncd\nab");
        let turned = grid.rotate_cw().rotate_cw().rotate_cw().rotate_cw();
        assert_eq!(turned, grid);
        assert_eq!(grid.transpose().transpose(), grid);
    }

    #[test]
    fn display_bools() {
        let grid = Grid::parse_with("#.\n.#", |byte| byte == b'#');
        assert_eq!(grid.to_string(), "#.\n.#");
    }
}
