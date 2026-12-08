# Bond Percolation

A Rust library for generating random lattices and analyzing clusters in bond percolation simulations.

## Installation

Add `bond_percolation` to your `Cargo.toml`:

```bash
cargo add bond_percolation
```

To enable lattice visualization, activate the optional `plot` feature:

```bash
cargo add bond_percolation --features plot
```

## Usage

### Generate a random lattice and compute cluster sizes

```rust
use bond_percolation::Lattice;

fn main() {
    let lattice = Lattice::new(30, 0.5);

    println!("{:?}", lattice.get_clusters_size());
    println!("{}", lattice.percolation());
}
```

This example generates a random square lattice of side length 30, where each edge is independently open with probability 0.5. It then identifies connected components using a Union-Find algorithm, retrieves their sizes, and determines whether a percolating cluster exists.

### Estimate the probability that the origin cluster reaches distance `n`

`origin_reaches_boundary(n)` checks whether the cluster of the central vertex
reaches any side of the square `B_n`, using paths that stay inside that square.
To estimate `P_p(A_n)`, repeat the event check over independent lattices:

```rust
use bond_percolation::Lattice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (length, radius, parameter, simulations) = (101, 20, 0.5, 1_000);
    let reached = (0..simulations)
        .map(|_| {
            let lattice = Lattice::new(length, parameter)?;
            Ok::<_, bond_percolation::LatticeError>(
                lattice.origin_reaches_boundary(radius)?,
            )
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|&event| event)
        .count();

    println!("Estimated P_p(A_n) = {}", reached as f64 / simulations as f64);
    Ok(())
}
```

The radius must satisfy `1 <= n <= (length - 1) / 2`, so the full square fits
inside the simulated lattice. For even lattice lengths, the origin is the
vertex at `(length / 2, length / 2)`.

### Visualize a lattice

Visualization requires the optional `plot` feature.

```rust
use bond_percolation::Lattice;
use bond_percolation::plot::plot_lattice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lattice = Lattice::new_random(30, 0.5);

    plot_lattice(&lattice, "lattice.svg")?;

    Ok(())
}
```

This example generates a random lattice and saves its visualization to `lattice.svg`.
