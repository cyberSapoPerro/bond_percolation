use rand::RngExt;
use std::collections::VecDeque;

fn vertex_id(row: usize, col: usize, length: usize) -> usize {
    row * length + col
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size:vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn root(&self, mut x: usize) -> usize {
        while self.parent[x] != x {
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let mut root_a = self.find(a);
        let mut root_b = self.find(b);
        if root_a == root_b {
            return;
        }
        if self.size[root_a] < self.size[root_b] {
            std::mem::swap(&mut root_a, &mut root_b);
        }
        self.parent[root_b] = root_a;
        self.size[root_a] += self.size[root_b];
    }

    fn get_clusters_data(&self) -> Vec<usize> {
        self.parent
            .iter()
            .enumerate()
            .filter_map(
                |(id, &parent)| {
                    if (id == parent) && (self.size[id] >= 2) 
                    {Some(self.size[id])} else {None}
                }
            )
            .collect()
    }

    fn union_find_algorithm(
        &mut self,
        lattice: (&Vec<Vec<isize>>, &Vec<Vec<isize>>),
        length: usize
    ) {
        let (horizontal_edges, vertical_edges) = lattice;
        for (row, edges) in horizontal_edges.iter().enumerate() {
            for (col, &is_open) in edges.iter().enumerate() {
                if is_open == 1 {
                    let u = vertex_id(row, col, length);
                    let v = vertex_id(row, col + 1, length);
                    self.union(u, v);
                }
            }
        }
        for (row, edges) in vertical_edges.iter().enumerate() {
            for (col, &is_open) in edges.iter().enumerate() {
                if is_open == 1 {
                    let u = vertex_id(row, col, length);
                    let v = vertex_id(row + 1, col, length);
                    self.union(u, v);
                }
            }
        }
    }
}

/// A square lattice for bond percolation.
///
/// The lattice consists of `length × length` vertices connected by
/// horizontal and vertical edges. Each edge is independently opened
/// with the probability specified during construction.
///
/// Inactive edges are labeled -1. Labels greater than or equal to 1
/// identify connected clusters.
pub struct Lattice {
    length: usize,
    horizontal_edges: Vec<Vec<isize>>,
    vertical_edges: Vec<Vec<isize>>,
    union_find: UnionFind,
}

/// Errors that can occur when creating or manipulating a [`Lattice`].
#[derive(Debug)]
pub enum LatticeError {
    /// The lattice length must be at least 2.
    ShortLengthSize,
    /// The percolation parameter must be within the interval `[0, 1]`.
    ParameterOutOfBounds,
    /// The radius must fit a non-empty square centered in the lattice.
    RadiusOutOfBounds,
}

impl std::fmt::Display for LatticeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ShortLengthSize => {
                write!(f, "Length should be greatter than 2")
            }
            Self::ParameterOutOfBounds => {
                write!(f, "The parameter should be between 0 and 1")
            }
            Self::RadiusOutOfBounds => {
                write!(f, "The radius must define a square inside the lattice")
            }
        }
    }
}

impl std::error::Error for LatticeError {}

impl Lattice {
    /// Returns the side length of the square lattice, measured in vertices.
    pub fn length(&self) -> usize {
        self.length
    }

    /// Returns references to the horizontal and vertical edge matrices.
    ///
    /// The returned tuple contains:
    ///
    /// - The horizontal edge matrix, with dimensions
    ///   `length × (length - 1)`.
    /// - The vertical edge matrix, with dimensions
    ///   `(length - 1) × length`.
    ///
    /// Every open edge contains the root vertex identifier of its connected component.
    /// Closed edges remain represented by `-1`.
    ///
    /// The returned references provide read-only access to the matrices.
    pub fn lattice(&self) -> (&[Vec<isize>], &[Vec<isize>]) {
        (&self.horizontal_edges, &self.vertical_edges)
    }

    /// Creates a random square lattice for bond percolation.
    ///
    /// Each horizontal and vertical edge is independently opened with
    /// probability `parameter` and closed with probability `1 - parameter`.
    ///
    /// After generating the edges, the method identifies connected
    /// components using the union-find algorithm and labels every open edge
    /// with the root vertex identifier of the component containing its
    /// first endpoint.
    ///
    /// # Arguments
    ///
    /// * `length` - Number of vertices along each side of the lattice.
    /// * `parameter` - Probability of an edge being open, in the interval
    ///   `[0, 1]`.
    ///
    /// # Returns
    ///
    /// A `Result` containing the constructed lattice on success, or a
    /// `LatticeError` if an argument is invalid.
    ///
    /// # Errors
    ///
    /// Returns [`LatticeError::ShortLengthSize`] if `length < 2`.
    ///
    /// Returns [`LatticeError::ParameterOutOfBounds`] if `parameter`
    /// is outside `[0, 1]` or is NaN.
    pub fn new(length: usize, parameter: f64) -> Result<Self, LatticeError> {

        if length < 2 {
            return Err(LatticeError::ShortLengthSize)
        }
        if !(0.0..=1.0).contains(&parameter) {
            return Err(LatticeError::ParameterOutOfBounds)
        }

        let (mut horizontal_edges, mut vertical_edges) =
            Lattice::generate_random_edges(length, parameter);
        let mut uf = UnionFind::new(length*length);

        uf.union_find_algorithm(
            (&horizontal_edges, &vertical_edges),
            length
            );

        Lattice::label_lattice(
            (&mut horizontal_edges, &mut vertical_edges), 
            length, 
            &mut uf
            );


        Ok(Self {
            length,
            horizontal_edges,
            vertical_edges,
            union_find: uf,
        })
    }

    fn generate_random_edges(
        length: usize,
        parameter: f64
    ) -> (Vec<Vec<isize>>, Vec<Vec<isize>>) {
        let mut rng = rand::rng();

        let mut horizontal_edges = vec![vec![0; length - 1]; length];
        let mut vertical_edges = vec![vec![0; length]; length - 1];

        for row in &mut horizontal_edges {
            for edge in row.iter_mut() {
                *edge = if rng.random_bool(parameter) {1} else {-1}
            }
        }
        for row in &mut vertical_edges {
            for edge in row.iter_mut() {
                *edge = if rng.random_bool(parameter) {1} else {-1}
            }
        }
        (horizontal_edges, vertical_edges)
    }

    fn label_lattice(
        lattice: (&mut Vec<Vec<isize>>, &mut Vec<Vec<isize>>),
        length: usize,
        uf: &mut UnionFind,
        ){
        let (horizontal_edges, vertical_edges) = lattice;
        for row in 0..length {
            for col in 0..length - 1 {
                if horizontal_edges[row][col] == 1 {
                    let u = vertex_id(row, col, length);
                    horizontal_edges[row][col] = uf.find(u) as isize;
                }
            }
        }
        for row in 0..length - 1 {
            for col in 0..length {
                if vertical_edges[row][col] == 1 {
                    let u = vertex_id(row, col, length);
                    vertical_edges[row][col] = uf.find(u) as isize;
                }
            }
        }
    }

    /// Returns the sizes of all non-singleton connected clusters.
    ///
    /// Each element of the returned vector is the number of vertices in a
    /// distinct cluster containing at least two vertices. Isolated vertices
    /// are excluded. The vector's order is not guaranteed.
    pub fn get_clusters_size(&self) -> Vec<usize> {
        self.union_find.get_clusters_data()
    }

    /// Returns the cluster containing the central vertex if it spans both
    /// pairs of opposite boundaries, or `None` otherwise.
    pub fn percolation(&self) -> Option<isize> {
        let center = self.length / 2;
        let origin = vertex_id(center, center, self.length);
        let cluster = self.union_find.root(origin);

        let spans_top_bottom = (0..self.length).any(|col| {
            self.union_find.root(vertex_id(0, col, self.length)) == cluster
                && self
                    .union_find
                    .root(vertex_id(self.length - 1, col, self.length))
                    == cluster
        });
        let spans_left_right = (0..self.length).any(|row| {
            self.union_find.root(vertex_id(row, 0, self.length)) == cluster
                && self
                    .union_find
                    .root(vertex_id(row, self.length - 1, self.length))
                    == cluster
        });

        (spans_top_bottom && spans_left_right).then_some(cluster as isize)
    }

    /// Checks whether the open cluster of the central vertex reaches the
    /// boundary of the square of the given radius.
    ///
    /// The square `B_radius` contains vertices whose row and column differ
    /// from the central vertex by at most `radius`. Only paths contained
    /// within this square are considered. For even lattice lengths, the
    /// central vertex is at `(length / 2, length / 2)`.
    ///
    /// # Errors
    ///
    /// Returns [`LatticeError::RadiusOutOfBounds`] if `radius` is zero or
    /// the square does not fit inside the lattice.
    pub fn origin_reaches_boundary(&self, radius: usize) -> Result<bool, LatticeError> {
        let max_radius = (self.length - 1) / 2;
        if radius == 0 || radius > max_radius {
            return Err(LatticeError::RadiusOutOfBounds);
        }

        let center = self.length / 2;
        let min_row = center - radius;
        let max_row = center + radius;
        let min_col = center - radius;
        let max_col = center + radius;
        let mut visited = vec![false; self.length * self.length];
        let mut queue = VecDeque::new();
        let origin = vertex_id(center, center, self.length);
        visited[origin] = true;
        queue.push_back(origin);

        while let Some(vertex) = queue.pop_front() {
            let row = vertex / self.length;
            let col = vertex % self.length;

            if row == min_row || row == max_row || col == min_col || col == max_col {
                return Ok(true);
            }

            let mut visit_neighbor = |neighbor: usize, edge_is_open: bool| {
                if edge_is_open && !visited[neighbor] {
                    visited[neighbor] = true;
                    queue.push_back(neighbor);
                }
            };

            if col > min_col {
                visit_neighbor(
                    vertex_id(row, col - 1, self.length),
                    self.horizontal_edges[row][col - 1] != -1,
                );
            }
            if col < max_col {
                visit_neighbor(
                    vertex_id(row, col + 1, self.length),
                    self.horizontal_edges[row][col] != -1,
                );
            }
            if row > min_row {
                visit_neighbor(
                    vertex_id(row - 1, col, self.length),
                    self.vertical_edges[row - 1][col] != -1,
                );
            }
            if row < max_row {
                visit_neighbor(
                    vertex_id(row + 1, col, self.length),
                    self.vertical_edges[row][col] != -1,
                );
            }
        }

        Ok(false)
    }
}

#[cfg(test)]
mod percolation_tests {
    use super::{Lattice, UnionFind};

    fn lattice_with_open_edges(
        length: usize,
        horizontal: &[(usize, usize)],
        vertical: &[(usize, usize)],
    ) -> Lattice {
        let mut horizontal_edges = vec![vec![-1; length - 1]; length];
        let mut vertical_edges = vec![vec![-1; length]; length - 1];

        for &(row, col) in horizontal {
            horizontal_edges[row][col] = 1;
        }
        for &(row, col) in vertical {
            vertical_edges[row][col] = 1;
        }

        let mut union_find = UnionFind::new(length * length);
        union_find.union_find_algorithm((&horizontal_edges, &vertical_edges), length);
        Lattice::label_lattice(
            (&mut horizontal_edges, &mut vertical_edges),
            length,
            &mut union_find,
        );

        Lattice {
            length,
            horizontal_edges,
            vertical_edges,
            union_find,
        }
    }

    #[test]
    fn percolation_requires_the_origin_cluster_to_span_both_directions() {
        let length = 5;
        let horizontal = (0..length - 1).map(|col| (2, col)).collect::<Vec<_>>();
        let vertical = (0..length - 1).map(|row| (row, 2)).collect::<Vec<_>>();
        let lattice = lattice_with_open_edges(length, &horizontal, &vertical);

        assert!(lattice.percolation().is_some());
    }

    #[test]
    fn percolation_rejects_a_cluster_that_spans_only_top_to_bottom() {
        let vertical = (0..4).map(|row| (row, 2)).collect::<Vec<_>>();
        let lattice = lattice_with_open_edges(5, &[], &vertical);

        assert_eq!(lattice.percolation(), None);
    }

    #[test]
    fn percolation_rejects_a_spanning_cluster_that_excludes_the_origin() {
        let length = 5;
        let mut horizontal = Vec::new();
        let mut vertical = Vec::new();
        for col in 0..length - 1 {
            horizontal.push((0, col));
            horizontal.push((length - 1, col));
        }
        for row in 0..length - 1 {
            vertical.push((row, 0));
            vertical.push((row, length - 1));
        }
        let lattice = lattice_with_open_edges(length, &horizontal, &vertical);

        assert_eq!(lattice.percolation(), None);
    }
}
