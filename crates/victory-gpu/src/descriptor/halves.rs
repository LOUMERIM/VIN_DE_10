//! The views of 16-bit buffers shown to programs that move halves as they are
//! (`victory_shader::emit::HostShader::half_views`, `VICTORY_HALF_VIEWS`): a view in a float or
//! signed format is shown as its unsigned twin; the title's own `R16G16B16A16_UINT` and
//! `R16_UINT` serve as they are.
//!
//! From fxceless/victory-fork#927 by tippythetaidum, by way of pull request 578 of
//! VIctory-Belobug-AMD (pr0vId3nce, 1a29b5cfc).

use super::View;

/// Buffer views: dimension 1 in the title's description of either kind.
const BUFFER: u32 = 1;

/// The unsigned integer format with the layout of a 16-bit float or
/// signed integer format (one, two or four channels), if `format` is one.
fn half_format(format: u32) -> Option<u32> {
    match format {
        // R16G16B16A16_FLOAT and _SINT: R16G16B16A16_UINT.
        10 | 14 => Some(12),
        // R16G16_FLOAT and _SINT: R16G16_UINT.
        34 | 38 => Some(36),
        // R16_FLOAT and _SINT: R16_UINT.
        54 | 59 => Some(57),
        _ => None,
    }
}

/// `view` as a program is shown it where it moves a buffer's 16-bit channels as unsigned
/// integers: a buffer view in a 16-bit float or signed format, in the unsigned format of the
/// same layout. `None` for every other view: the title's own serves.
pub(crate) fn half_view(view: &View) -> Option<View> {
    let mut twin = view.clone();
    let format = match &mut twin {
        View::Shader(_, Some(desc)) | View::Unordered(_, _, Some(desc)) if desc[1] == BUFFER => &mut desc[0],
        View::Placed(_, resource, desc) if resource[0] == BUFFER && desc[1] == BUFFER => &mut desc[0],
        _ => return None,
    };
    *format = half_format(*format)?;
    Some(twin)
}

/// The format of `view`, a buffer view through which a program moves 16-bit channels as
/// unsigned integers, if those integers are not what the console gives: a format of wider
/// channels, a normalised one or a signed 8-bit one, whose values the console converts to and
/// from halves. `None` for the formats the integers serve exactly and for any other view.
pub(crate) fn half_inexact(view: &View) -> Option<u32> {
    // R16G16B16A16, R16G16 and R16 (float, unsigned, signed), then
    // R10G10B10A2, R8G8B8A8, R8G8 and R8 unsigned.
    const EXACT: [u32; 13] = [10, 12, 14, 34, 36, 38, 54, 57, 59, 25, 30, 50, 62];
    let format = match view {
        View::Shader(_, Some(desc)) | View::Unordered(_, _, Some(desc)) if desc[1] == BUFFER => desc[0],
        View::Placed(_, resource, desc) if resource[0] == BUFFER && desc[1] == BUFFER => desc[0],
        _ => return None,
    };
    (!EXACT.contains(&format)).then_some(format)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(format: u32, dimension: u32) -> [u32; 10] {
        [format, dimension, 5768, 0, 0, 0, 64, 0, 0, 0]
    }

    /// Only 16-bit float and signed buffer views are shown as another view, the unsigned twin
    /// of the same layout.
    #[test]
    fn only_16_bit_float_and_signed_buffer_views_get_an_unsigned_twin() {
        for (format, unsigned) in [(10, 12), (14, 12), (34, 36), (38, 36), (54, 57), (59, 57)] {
            assert_eq!(half_format(format), Some(unsigned));
            assert_eq!(crate::resource::element(format), crate::resource::element(unsigned), "format {format}");
        }
        for other in [0, 12, 36, 57, 11, 13, 35, 37, 56, 58, 42, 17, 30, 61] {
            assert_eq!(half_format(other), None, "format {other}");
        }
        let twin = |view: View| half_view(&view);
        assert_eq!(
            twin(View::Unordered(7, 0, Some(words(10, BUFFER)))),
            Some(View::Unordered(7, 0, Some(words(12, BUFFER))))
        );
        assert_eq!(twin(View::Shader(7, Some(words(54, BUFFER)))), Some(View::Shader(7, Some(words(57, BUFFER)))));
        // The title's kind, a texture view, a view without a description, a constant buffer.
        assert_eq!(twin(View::Unordered(7, 0, Some(words(12, BUFFER)))), None);
        assert_eq!(twin(View::Shader(7, Some(words(57, BUFFER)))), None);
        assert_eq!(twin(View::Unordered(7, 0, Some(words(10, 4)))), None);
        assert_eq!(twin(View::Shader(7, None)), None);
        assert_eq!(twin(View::Constant(0x1000, 256)), None);
    }

    /// The buffer views whose values the console would convert are named; the title's are not.
    #[test]
    fn views_whose_values_the_console_would_convert_are_named() {
        for exact in [10, 12, 14, 34, 36, 38, 54, 57, 59, 25, 30, 50, 62] {
            assert_eq!(half_inexact(&View::Unordered(7, 0, Some(words(exact, BUFFER)))), None, "format {exact}");
        }
        for inexact in [41, 42, 11, 28, 64, 0] {
            assert_eq!(half_inexact(&View::Shader(7, Some(words(inexact, BUFFER)))), Some(inexact));
        }
        assert_eq!(half_inexact(&View::Shader(7, Some(words(41, 4)))), None);
    }
}
