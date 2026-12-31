//! What the shapes of placed views ([`super::Views`]) differ in: they were
//! taken for as many as a title has kinds of textures and buffers, and the
//! world's grow by 1,750 a second with no end (all 4,194,304 numbers gone
//! after 40 minutes, 1.2 GB; run stead1-k, 2026-12-29).

use super::{SHAPE, SHAPE_BLOCK, SHAPES, Shape};

/// The last `most` shapes numbered below `count`.
fn last(count: usize, most: usize) -> Vec<Shape> {
    (count.min(SHAPES).saturating_sub(most)..count.min(SHAPES))
        .filter_map(|at| SHAPE.get(at / SHAPE_BLOCK)?.get()?.get(at % SHAPE_BLOCK)?.get().copied())
        .collect()
}

/// Word `k` of a shape: 0 to 13 the resource's, 14 to 27 the view's (its
/// words 0 to 9, then 12 to 15), and its name.
fn word(shape: &mut Shape, k: usize) -> &mut u32 {
    if k < 14 { &mut shape.1[k] } else { &mut shape.2[k - 14] }
}

fn name(k: usize) -> String {
    match k {
        0..14 => format!("resource {k}"),
        14..24 => format!("view {}", k - 14),
        _ => format!("view {}", k - 12),
    }
}

/// How many different shapes are left when a word is taken for the same in
/// all: the word that leaves the fewest, then the next beside it, up to six.
fn told(mut shapes: Vec<Shape>) -> String {
    use std::collections::HashSet;
    let mut out = format!("{} shapes", shapes.len());
    let mut left = shapes.iter().collect::<HashSet<_>>().len();
    for _ in 0..6 {
        let Some((k, n)) = (0..28)
            .map(|k| {
                let without = shapes.iter().map(|s| {
                    let mut s = *s;
                    *word(&mut s, k) = 0;
                    s
                });
                (k, without.collect::<HashSet<_>>().len())
            })
            .min_by_key(|&(_, n)| n)
        else {
            break;
        };
        if n >= left || left <= 1 {
            break;
        }
        let values: HashSet<u32> = shapes.iter().map(|s| *word(&mut { *s }, k)).collect();
        let (low, high) = (values.iter().min().unwrap_or(&0), values.iter().max().unwrap_or(&0));
        out += &format!("; without {} ({} values, {low:#x} to {high:#x}) {n}", name(k), values.len());
        for s in &mut shapes {
            *word(s, k) = 0;
        }
        left = n;
    }
    out
}

/// For the memory line: what the last 4,096 shapes differ in, buffers and
/// textures apart, and three of the last buffers'.
pub(super) fn differ(count: usize) -> String {
    let (buffers, textures): (Vec<Shape>, Vec<Shape>) = last(count, 4096).into_iter().partition(|s| s.1[0] == 1);
    let some = buffers.iter().rev().step_by(97).take(3).map(|s| format!(" {:x?} {:x?} {}", s.1, s.2, s.0)).collect::<String>();
    format!("buffers: {}; textures: {}; some buffers:{some}", told(buffers), told(textures))
}

#[test]
fn the_words_that_differ_are_named() {
    let shapes: Vec<Shape> = (0..100u32)
        .map(|n| {
            let (mut resource, mut view) = ([7; 14], [9; 14]);
            (resource[4], view[12]) = (n * 16, n / 10);
            (false, resource, view)
        })
        .collect();
    assert_eq!(
        told(shapes),
        "100 shapes; without resource 4 (100 values, 0x0 to 0x630) 10; without view 14 (10 values, 0x0 to 0x9) 1"
    );
}
