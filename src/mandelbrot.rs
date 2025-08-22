use num_complex::Complex;
use rayon::prelude::*;
use wide::{f64x4, CmpLe};

const MAX_ITERATIONS: u32 = 256;

// 辅助函数：根据迭代次数返回灰度值
fn iterations_to_grayscale(iterations: u32) -> u8 {
    if iterations >= MAX_ITERATIONS {
        0
    } else {
        (iterations % 256) as u8
    }
}

// --- 1. 标量顺序实现 (Baseline) ---
fn mandelbrot_scalar_point(c: Complex<f64>) -> u32 {
    let mut z = Complex::new(0.0, 0.0);
    for i in 0..MAX_ITERATIONS {
        if z.norm_sqr() > 4.0 {
            return i;
        }
        z = z * z + c;
    }
    MAX_ITERATIONS
}

pub fn scalar_sequential(width: usize, height: usize, x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Vec<u8> {
    let mut buffer = vec![0; width * height];
    let x_step = (x_max - x_min) / width as f64;
    let y_step = (y_max - y_min) / height as f64;

    for y in 0..height {
        for x in 0..width {
            let c = Complex::new(x_min + x as f64 * x_step, y_min + y as f64 * y_step);
            buffer[y * width + x] = iterations_to_grayscale(mandelbrot_scalar_point(c));
        }
    }
    buffer
}

// --- 2. 标量并行实现 (Rayon) ---
pub fn scalar_parallel(width: usize, height: usize, x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Vec<u8> {
    let mut buffer = vec![0; width * height];
    let x_step = (x_max - x_min) / width as f64;
    let y_step = (y_max - y_min) / height as f64;

    buffer.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
        for x in 0..width {
            let c = Complex::new(x_min + x as f64 * x_step, y_min + y as f64 * y_step);
            row[x] = iterations_to_grayscale(mandelbrot_scalar_point(c));
        }
    });
    buffer
}

// --- 3. SIMD 顺序实现 (wide) ---
fn mandelbrot_simd_point(c_re: f64x4, c_im: f64x4) -> f64x4 {
    let mut z_re = f64x4::splat(0.0);
    let mut z_im = f64x4::splat(0.0);
    let mut iterations = f64x4::splat(0.0);
    let max_iter_f = f64x4::splat(MAX_ITERATIONS as f64);

    for _ in 0..MAX_ITERATIONS {
        let z_re2 = z_re * z_re;
        let z_im2 = z_im * z_im;

        let still_iterating_mask = (z_re2 + z_im2).cmp_le(f64x4::splat(4.0));
        if !still_iterating_mask.any() {
            break;
        }

        let next_z_re = (z_re2 - z_im2) + c_re;
        let next_z_im = (z_re + z_re) * z_im + c_im;

        z_re = next_z_re.blend(z_re, still_iterating_mask);
        z_im = next_z_im.blend(z_im, still_iterating_mask);

        iterations = (iterations + f64x4::splat(1.0)).blend(iterations, still_iterating_mask);
    }
    iterations
}

pub fn simd_sequential(width: usize, height: usize, x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Vec<u8> {
    let mut buffer = vec![0; width * height];
    let x_step = (x_max - x_min) / width as f64;
    let y_step = (y_max - y_min) / height as f64;

    for y in 0..height {
        let c_im = f64x4::splat(y_min + y as f64 * y_step);
        for x_chunk in (0..width).step_by(4) {
            let x_vals = [x_chunk as f64, (x_chunk + 1) as f64, (x_chunk + 2) as f64, (x_chunk + 3) as f64];
            let c_re = f64x4::from(x_vals) * f64x4::splat(x_step) + f64x4::splat(x_min);
            
            let results = mandelbrot_simd_point(c_re, c_im);
            let results_arr: [f64; 4] = results.into();

            for i in 0..4 {
                if x_chunk + i < width {
                    buffer[y * width + x_chunk + i] = iterations_to_grayscale(results_arr[i] as u32);
                }
            }
        }
    }
    buffer
}

// --- 4. SIMD 并行实现 (Rayon + wide) ---
pub fn simd_parallel(width: usize, height: usize, x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Vec<u8> {
    let mut buffer = vec![0; width * height];
    let x_step = (x_max - x_min) / width as f64;
    let y_step = (y_max - y_min) / height as f64;

    buffer.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
        let c_im = f64x4::splat(y_min + y as f64 * y_step);
        for x_chunk in (0..width).step_by(4) {
            let x_vals = [x_chunk as f64, (x_chunk + 1) as f64, (x_chunk + 2) as f64, (x_chunk + 3) as f64];
            let c_re = f64x4::from(x_vals) * f64x4::splat(x_step) + f64x4::splat(x_min);

            let results = mandelbrot_simd_point(c_re, c_im);
            let results_arr: [f64; 4] = results.into();

            for i in 0..4 {
                if x_chunk + i < width {
                    row[x_chunk + i] = iterations_to_grayscale(results_arr[i] as u32);
                }
            }
        }
    });
    buffer
}
