pub mod core;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use rayon::prelude::*;

use crate::core::encoder::create_data as create_data_core;
use crate::core::matrix::build_matrix as build_matrix_core;
use crate::core::reed_solomon::{
    generator_polynomial, rs_encode as rs_encode_core, rs_encode_with_gen,
};
use crate::core::render::{render_ascii, render_png, render_svg};
use crate::core::tables::ErrorCorrection;

#[pyfunction]
fn rs_encode<'py>(py: Python<'py>, data: &[u8], ec_count: usize) -> Bound<'py, PyBytes> {
    let ec = rs_encode_core(data, ec_count);
    PyBytes::new(py, &ec)
}

#[pyfunction]
fn rs_encode_batch<'py>(
    py: Python<'py>,
    blocks: Vec<Vec<u8>>,
    ec_count: usize,
) -> Vec<Bound<'py, PyBytes>> {
    let gen = generator_polynomial(ec_count);
    let gen_tail = &gen[1..];
    let mut out = vec![0u8; ec_count];
    blocks
        .iter()
        .map(|block| {
            rs_encode_with_gen(block, gen_tail, &mut out);
            PyBytes::new(py, &out)
        })
        .collect()
}

#[pyfunction]
#[pyo3(signature = (data, error_correction=0, version=None, optimize=20))]
fn create_data<'py>(
    py: Python<'py>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    optimize: usize,
) -> PyResult<(u8, Bound<'py, PyBytes>)> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let (ver, codewords) =
        create_data_core(data, ec, version, optimize).map_err(PyValueError::new_err)?;
    Ok((ver, PyBytes::new(py, &codewords)))
}

#[pyfunction]
#[pyo3(signature = (data, error_correction=0, version=None, optimize=20, mask_pattern=None))]
fn make_matrix_flat<'py>(
    py: Python<'py>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<(u8, usize, Bound<'py, PyBytes>)> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let (ver, size, modules) = py
        .allow_threads(|| build_matrix_core(data, ec, version, optimize, mask_pattern))
        .map_err(PyValueError::new_err)?;
    Ok((ver, size, PyBytes::new(py, &modules)))
}

#[pyfunction]
#[pyo3(signature = (data, error_correction=0, version=None, optimize=20, mask_pattern=None))]
fn make_matrix(
    py: Python<'_>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<Vec<Vec<bool>>> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let (_, size, modules) = py
        .allow_threads(|| build_matrix_core(data, ec, version, optimize, mask_pattern))
        .map_err(PyValueError::new_err)?;
    Ok(modules
        .chunks_exact(size)
        .map(|row| row.iter().map(|&b| b != 0).collect())
        .collect())
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (data, error_correction=0, version=None, box_size=10, border=4, optimize=20, mask_pattern=None))]
fn make_svg<'py>(
    py: Python<'py>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    box_size: usize,
    border: usize,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<Bound<'py, PyBytes>> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let svg = py
        .allow_threads(|| {
            let (_, size, modules) = build_matrix_core(data, ec, version, optimize, mask_pattern)?;
            Ok::<Vec<u8>, &'static str>(render_svg(&modules, size, box_size, border))
        })
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &svg))
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (data, error_correction=0, version=None, box_size=10, border=4, optimize=20, mask_pattern=None))]
fn make_png<'py>(
    py: Python<'py>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    box_size: usize,
    border: usize,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<Bound<'py, PyBytes>> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let png = py
        .allow_threads(|| {
            let (_, size, modules) = build_matrix_core(data, ec, version, optimize, mask_pattern)?;
            Ok::<Vec<u8>, &'static str>(render_png(&modules, size, box_size, border))
        })
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &png))
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (data, error_correction=0, version=None, border=4, invert=false, optimize=20, mask_pattern=None))]
fn make_ascii(
    py: Python<'_>,
    data: &[u8],
    error_correction: u8,
    version: Option<u8>,
    border: usize,
    invert: bool,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<String> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    py.allow_threads(|| {
        let (_, size, modules) = build_matrix_core(data, ec, version, optimize, mask_pattern)?;
        Ok::<String, &'static str>(render_ascii(&modules, size, border, invert))
    })
    .map_err(PyValueError::new_err)
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (items, error_correction=0, version=None, box_size=10, border=4, optimize=20, mask_pattern=None))]
fn make_batch_png<'py>(
    py: Python<'py>,
    items: Vec<Vec<u8>>,
    error_correction: u8,
    version: Option<u8>,
    box_size: usize,
    border: usize,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<Vec<Bound<'py, PyBytes>>> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let results = py
        .allow_threads(|| {
            items
                .par_iter()
                .map(|data| {
                    let (_, size, modules) =
                        build_matrix_core(data, ec, version, optimize, mask_pattern)?;
                    Ok::<Vec<u8>, &'static str>(render_png(&modules, size, box_size, border))
                })
                .collect::<Result<Vec<Vec<u8>>, &'static str>>()
        })
        .map_err(PyValueError::new_err)?;
    Ok(results.into_iter().map(|b| PyBytes::new(py, &b)).collect())
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (items, error_correction=0, version=None, box_size=10, border=4, optimize=20, mask_pattern=None))]
fn make_batch_svg<'py>(
    py: Python<'py>,
    items: Vec<Vec<u8>>,
    error_correction: u8,
    version: Option<u8>,
    box_size: usize,
    border: usize,
    optimize: usize,
    mask_pattern: Option<u8>,
) -> PyResult<Vec<Bound<'py, PyBytes>>> {
    let ec = ErrorCorrection::from_u8(error_correction)
        .ok_or_else(|| PyValueError::new_err("Invalid error_correction level (expected 0..=3)"))?;
    let results = py
        .allow_threads(|| {
            items
                .par_iter()
                .map(|data| {
                    let (_, size, modules) =
                        build_matrix_core(data, ec, version, optimize, mask_pattern)?;
                    Ok::<Vec<u8>, &'static str>(render_svg(&modules, size, box_size, border))
                })
                .collect::<Result<Vec<Vec<u8>>, &'static str>>()
        })
        .map_err(PyValueError::new_err)?;
    Ok(results.into_iter().map(|b| PyBytes::new(py, &b)).collect())
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rs_encode, m)?)?;
    m.add_function(wrap_pyfunction!(rs_encode_batch, m)?)?;
    m.add_function(wrap_pyfunction!(create_data, m)?)?;
    m.add_function(wrap_pyfunction!(make_matrix_flat, m)?)?;
    m.add_function(wrap_pyfunction!(make_matrix, m)?)?;
    m.add_function(wrap_pyfunction!(make_svg, m)?)?;
    m.add_function(wrap_pyfunction!(make_png, m)?)?;
    m.add_function(wrap_pyfunction!(make_ascii, m)?)?;
    m.add_function(wrap_pyfunction!(make_batch_png, m)?)?;
    m.add_function(wrap_pyfunction!(make_batch_svg, m)?)?;
    Ok(())
}
