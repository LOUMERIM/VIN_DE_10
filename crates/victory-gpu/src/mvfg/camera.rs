//! Where what stands still in the scene was in the frame before, and goes in
//! this one, from the title's own camera of both.
//!
//! The motion vectors say it only of what a frame shows. What a face covers in
//! this frame was seen in the one before, whose vectors say where it came
//! from, not where it goes; with the camera's two matrices that is known too.

/// A matrix for row vectors: `v * M`.
type Matrix = [[f32; 4]; 4];
type Exact = [[f64; 4]; 4];

/// The title's camera in the constants of its upscaling pass, as read from
/// their start: this frame's view and projection, the view of the frame before
/// (from this frame's place) and its projection. Bytes from the start.
const VIEW: usize = 0;
const PROJECTION: usize = 64;
const VIEW_BEFORE: usize = 224;
const PROJECTION_BEFORE: usize = 288;
/// The bytes read.
pub(crate) const BYTES: usize = 352;

fn exact(m: &Matrix) -> Exact {
    m.map(|row| row.map(f64::from))
}

fn times(a: &Exact, b: &Exact) -> Exact {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..4).map(|k| a[i][k] * b[k][j]).sum()))
}

/// None where there is none (or nearly).
fn inverse(m: &Exact) -> Option<Exact> {
    let mut a = *m;
    let mut b: Exact = std::array::from_fn(|i| std::array::from_fn(|j| f64::from(u8::from(i == j))));
    for column in 0..4 {
        let best = (column..4).max_by(|&i, &j| a[i][column].abs().total_cmp(&a[j][column].abs()))?;
        a.swap(column, best);
        b.swap(column, best);
        let by = a[column][column];
        if by.abs() < 1e-12 || !by.is_finite() {
            return None;
        }
        a[column] = a[column].map(|x| x / by);
        b[column] = b[column].map(|x| x / by);
        for row in (0..4).filter(|&row| row != column) {
            let by = a[row][column];
            let (from, into) = (a[column], b[column]);
            for i in 0..4 {
                a[row][i] -= by * from[i];
                b[row][i] -= by * into[i];
            }
        }
    }
    Some(b)
}

/// From a pixel of an image of `size` and its depth (`x, y, depth, 1`) to
/// clip space.
fn to_clip(size: [u32; 2]) -> Exact {
    let [w, h] = size.map(f64::from);
    [[2.0 / w, 0.0, 0.0, 0.0], [0.0, -2.0 / h, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [-1.0, 1.0, 0.0, 1.0]]
}

/// The way from a pixel of this frame, with its depth, to where the same thing
/// was in the frame before if it stands still: `[x, y, depth, 1] * M` is that
/// pixel and depth, times its last part. `constants` begin with [`BYTES`] of
/// the title's; `size` is that of the depth and vectors. None if they do not
/// hold two cameras.
pub(crate) fn before(constants: &[u8], size: [u32; 2]) -> Option<Matrix> {
    let matrix = |at: usize| -> Option<Matrix> {
        let bytes = constants.get(at..at + 64)?;
        let word = |i: usize| f32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        let m: Matrix = std::array::from_fn(|r| std::array::from_fn(|c| word((r * 4 + c) * 4)));
        m.iter().flatten().all(|x| x.is_finite()).then_some(m)
    };
    // (Without the projections' shift of part of a pixel, another each frame:
    // the vectors are without it.)
    let still = |mut p: Matrix| {
        p[2][0] = 0.0;
        p[2][1] = 0.0;
        p
    };
    let now = times(&exact(&matrix(VIEW)?), &exact(&still(matrix(PROJECTION)?)));
    let then = times(&exact(&matrix(VIEW_BEFORE)?), &exact(&still(matrix(PROJECTION_BEFORE)?)));
    let pixel = to_clip(size);
    let way = times(&times(&times(&pixel, &inverse(&now)?), &then), &inverse(&pixel)?);
    Some(way.map(|row| row.map(|x| x as f32)))
}

/// The way back of what [`before`] gives.
pub(super) fn back(way: &Matrix) -> Option<Matrix> {
    Some(inverse(&exact(way))?.map(|row| row.map(|x| x as f32)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn along(m: &Matrix, x: f32, y: f32, depth: f32) -> [f32; 3] {
        let v = [x, y, depth, 1.0];
        let r: [f32; 4] = std::array::from_fn(|c| (0..4).map(|k| v[k] * m[k][c]).sum());
        [r[0] / r[3], r[1] / r[3], r[2] / r[3]]
    }

    /// The title's layout: depth 0.05 / distance, the view looking along -z.
    fn constants(turned: f32, moved: f32) -> Vec<u8> {
        let mut words = [0f32; BYTES / 4];
        let mut put = |at: usize, m: Matrix| {
            for (i, x) in m.into_iter().flatten().enumerate() {
                words[at / 4 + i] = x;
            }
        };
        let (s, c) = turned.sin_cos();
        let one = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let projection = |shift: f32| [[1.25, 0.0, 0.0, 0.0], [0.0, 2.25, 0.0, 0.0], [shift, shift, 0.0, -1.0], [0.0, 0.0, 0.05, 0.0]];
        put(VIEW, one);
        put(PROJECTION, projection(0.001));
        put(VIEW_BEFORE, [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0], [moved, 0.0, 0.0, 1.0]]);
        put(PROJECTION_BEFORE, projection(-0.0005));
        words.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    #[test]
    fn what_stands_still_goes_as_the_camera_says() {
        let size = [768, 432];
        // The camera went 0.1 m to one side: a thing 2 m away goes 24 pixels, one 20 m away 2.4.
        let way = before(&constants(0.0, 0.1), size).unwrap();
        for (distance, pixels) in [(2.0f32, 24.0f32), (20.0, 2.4)] {
            let [x, y, depth] = along(&way, 384.0, 216.0, 0.05 / distance);
            assert!((x - 384.0 - pixels).abs() < 0.01 && (y - 216.0).abs() < 0.01, "{x} {y}");
            assert!((depth - 0.05 / distance).abs() < 1e-5);
        }
        // It turned: everything goes as far, near or far away; and the way back leads back.
        let way = before(&constants(0.05, 0.0), size).unwrap();
        let [near, far] = [2.0f32, 200.0].map(|d| along(&way, 384.0, 216.0, 0.05 / d));
        assert!((near[0] - far[0]).abs() < 0.02 && (near[0] - 384.0).abs() > 20.0, "{near:?} {far:?}");
        let there = along(&way, 500.0, 100.0, 0.01);
        let again = along(&back(&way).unwrap(), there[0], there[1], there[2]);
        assert!((again[0] - 500.0).abs() < 0.02 && (again[1] - 100.0).abs() < 0.02, "{again:?}");
    }

    #[test]
    fn constants_without_cameras_give_none() {
        assert!(before(&[0; BYTES], [768, 432]).is_none());
        assert!(before(&[0; 100], [768, 432]).is_none());
        assert!(before(&[0xff; BYTES], [768, 432]).is_none());
    }
}
