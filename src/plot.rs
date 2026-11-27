use plotters::prelude::*;
use crate::Lattice;

/// Specifies how open edges should be colored when rendering a lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeColor {
    /// Colors each edge according to its coluster label.
    #[default]
    Cluster,
    /// Renders all open edges in solid black.
    Black,
    /// Renders all open edges in a user-provided RGB color.
    Custom(RGBColor),
    /// Highlights the percolating cluster and dims or hides non-percolating open edges.
    Percolating {
        /// Color used for edges belonging to the percolating cluster.
        highlight: RGBColor,
        /// Optional color for non-percolating open edges (`None` omits them).
        other: Option<RGBColor>,
    },
}

/// Renders a percolation lattice as an SVG image and saves it to the specified path.
///
/// Open edges are drawn and colored according to their cluster labels, while
/// closed edges are omitted. The resulting image is a square with a fixed cell
/// size and margin.
///
/// # Arguments
///
/// * `lattice` - The lattice to visualize.
/// * `output_path` - The file path where the SVG image will be saved.
/// * `color_mode` - Coliring strategy for open edges.
///
/// # Errors
///
/// Returns an error if drawing the image or saving the SVG file fails.
pub fn graph_lattice(
    lattice: &Lattice,
    output_path: &str,
    colors: EdgeColor,
) 
    -> Result<(), Box<dyn std::error::Error>>  {
    let length = lattice.length();
    let cell: usize = 20;
    let margin: usize = 30;
    let size = 2 * margin + (length - 1)* cell;
    let size = size as u32;
    let root = SVGBackend::new(output_path, (size, size))
        .into_drawing_area();
    root.fill(&WHITE)?;

    let percolating_cluster: Option<isize> = match colors {
        EdgeColor::Percolating { .. } => lattice.percolation(),
        _ => None,
    };

    let (horizontal_edges, vertical_edges) = lattice.lattice();

    let get_style = |cluster_id: isize| -> Option<ShapeStyle> {
        if cluster_id < 0 {
            return None;
        }

        match colors {
            EdgeColor::Cluster => Some(
                Palette99::pick(cluster_id as usize).stroke_width(2)
            ),
            EdgeColor::Percolating { highlight, other } => {
                if Some(cluster_id) == percolating_cluster {
                    Some(highlight.stroke_width(2))
                } else {
                    other.map(|c| c.stroke_width(1))
                }
            }
            EdgeColor::Black => Some(BLACK.stroke_width(2)),
            EdgeColor::Custom(rgb) => Some(rgb.stroke_width(2)),
        }
    };

    // Horizontal edges
    for y in 0..length {
        for x in 0..length - 1 {
            let cluster_id = horizontal_edges[y][x];
            let Some(style) = get_style(cluster_id) else {continue;};
            let x1 = (margin + x * cell) as i32;
            let y1 = (margin + y * cell) as i32;
            let x2 = x1 + cell as i32;
            root.draw(&PathElement::new(
                    vec![(x1, y1), (x2, y1)],
                    style
            ))?;
        }
    }

    // Vertical edges
    for y in 0..length - 1 {
        for x in 0..length {
            let cluster_id = vertical_edges[y][x];
            let Some(style) = get_style(cluster_id) else {continue;};
            let x1 = (margin + x * cell) as i32;
            let y1 = (margin + y * cell) as i32;
            let y2 = y1 + cell as i32;
            root.draw(&PathElement::new(
                    vec![(x1, y1), (x1, y2)],
                    style
            ))?;
        }
    }

    root.present()?;

    Ok(())
}
