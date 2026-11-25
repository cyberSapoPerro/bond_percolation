use plotters::prelude::*;
use crate::Lattice;

/// Specifies how open edges should be colored when rendering a lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeColor {
    /// Colors each edge according to its coluster label.
    #[defalut]
    Cluster,
    /// Renders all open edges in solid black.
    Black,
    /// Renders all open edges in a user-provided RGB color.
    Custom(RGBColor),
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

    let (horizontal_edges, vertical_edges) = lattice.lattice();

    let get_style = |cluster_id: isize| -> ShapeStyle {
        match colors {
            EdgeColor::Cluster => Palette99::pick(cluster_id as usize).stroke_width(2),
            EdgeColor::Black => BLACK.stroke_width(2),
            EdgeColor::Custom(rgb) => rgb.stroke_width(2),
        }
    };

    // Horizontal edges
    for y in 0..length {
        for x in 0..length - 1 {
            let cluster_id = horizontal_edges[y][x];
            if cluster_id == -1 {
                continue;
            }
            let x1 = (margin + x * cell) as i32;
            let y1 = (margin + y * cell) as i32;
            let x2 = x1 + cell as i32;
            root.draw(&PathElement::new(
                    vec![(x1, y1), (x2, y1)],
                    get_style(cluster_id),
            ))?;
        }
    }

    // Vertical edges
    for y in 0..length - 1 {
        for x in 0..length {
            let cluster_id = vertical_edges[y][x];
            if cluster_id == -1 {
                continue;
            }
            let x1 = (margin + x * cell) as i32;
            let y1 = (margin + y * cell) as i32;
            let y2 = y1 + cell as i32;
            root.draw(&PathElement::new(
                    vec![(x1, y1), (x1, y2)],
                    get_style(cluster_id),
            ))?;
        }
    }

    root.present()?;

    Ok(())
}
