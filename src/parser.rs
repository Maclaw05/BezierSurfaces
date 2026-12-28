use std::fmt;
use std::path::Path;

use glam::DVec3;

use crate::proj_core::geometry::BezierSurface;

const POINTS_PER_SURFACE: usize = 16;

#[derive(Debug)]
pub enum ParseError {
    Io(std::io::Error),
    InvalidLine { line: usize, content: String },
    IncompleteSurface { points: usize },
    Empty,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "Cannot read file: {err}"),
            Self::InvalidLine { line, content } => write!(
                f,
                "Line {line}: expected three numbers “x y z”, found “{content}”"
            ),
            Self::IncompleteSurface { points } => write!(
                f,
                "The file has {points} points, but each surface needs {POINTS_PER_SURFACE}: \
                 the last one is missing {}",
                POINTS_PER_SURFACE - points % POINTS_PER_SURFACE
            ),
            Self::Empty => write!(f, "The file contains no control points"),
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

pub fn load_surfaces(path: &Path) -> Result<Vec<BezierSurface>, ParseError> {
    let text = std::fs::read_to_string(path).map_err(ParseError::Io)?;
    parse_surfaces(&text)
}

pub fn parse_surfaces(text: &str) -> Result<Vec<BezierSurface>, ParseError> {
    let mut points = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let point = parse_point(line).ok_or_else(|| ParseError::InvalidLine {
            line: index + 1,
            content: line.to_owned(),
        })?;
        points.push(point);
    }

    if points.is_empty() {
        return Err(ParseError::Empty);
    }

    let (surfaces, rest) = points.as_chunks::<POINTS_PER_SURFACE>();
    if !rest.is_empty() {
        return Err(ParseError::IncompleteSurface {
            points: points.len(),
        });
    }
    Ok(surfaces
        .iter()
        .map(BezierSurface::from_rows_array)
        .collect())
}

fn parse_point(line: &str) -> Option<DVec3> {
    let mut numbers = line.split_whitespace().map(parse_number);
    let point = DVec3::new(numbers.next()??, numbers.next()??, numbers.next()??);
    numbers.next().is_none().then_some(point)
}

fn parse_number(token: &str) -> Option<f64> {
    let value: f64 = token.replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}
