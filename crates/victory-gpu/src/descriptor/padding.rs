//! Descriptions without what the title left in their padding.
//!
//! A resource description and a view's have words between and after their
//! fields, and a view's has the words of the kinds it is not. The title
//! fills neither: they hold whatever its stack held (small numbers, halves
//! of pointers, 0xffffffff). A view is known by its description here, so
//! the same view asked for twice was two views: 1,750 new shapes of placed
//! views a second, 1.2 GB after 40 minutes, when their 4,194,304 numbers
//! ran out and every further one became a table entry that is never let go
//! (run stead1-k, 2026-12-29).

/// The words of a `D3D12_RESOURCE_DESC` that are padding: before the
/// alignment (64 bits) and after the flags.
const RESOURCE: [usize; 2] = [1, 13];

/// `resource` with its padding zero.
pub(super) fn resource(mut resource: [u32; 14]) -> [u32; 14] {
    for k in RESOURCE {
        resource[k] = 0;
    }
    resource
}

/// The view's first ten words with what its kind does not have zero. A kind
/// Direct3D does not name is left as it is.
/// (`D3D12_SHADER_RESOURCE_VIEW_DESC`: format, kind, mapping, padding, then
/// the kind's own from word 4 on; `D3D12_UNORDERED_ACCESS_VIEW_DESC`:
/// format, kind, then the kind's own from word 2 on.)
fn view(unordered: bool, words: &mut [u32]) {
    let ends = if unordered {
        match words[1] {
            // First element (64 bits), elements, stride, counter's offset
            // (64 bits), flags.
            1 => 9,
            2 => 3,
            3 | 8 => 5,
            4 => 4,
            5 => 6,
            6 => 2,
            7 => 4,
            _ => return,
        }
    } else {
        match words[1] {
            // First element (64 bits), elements, stride, flags.
            1 => 9,
            // Lines, volumes, cubes: first level, levels, least level.
            2 | 8 | 9 => 7,
            3 | 10 => 9,
            4 => 8,
            5 => 10,
            6 => 4,
            // Samples' slices: first, count; a structure's address.
            7 | 11 => 6,
            _ => return,
        }
    };
    if !unordered {
        words[3] = 0;
    }
    words[ends..10].fill(0);
}

/// The view description of a resource object.
pub(super) fn object(unordered: bool, mut words: [u32; 10]) -> [u32; 10] {
    view(unordered, &mut words);
    words
}

/// The view description of memory the title placed itself: the first ten
/// words as an object's, the memory's address, three words nothing here
/// reads (left as they are) and one of padding (0, 9 and 0x7ffc in the same
/// views of run shp1-k).
pub(super) fn placed(unordered: bool, mut words: [u32; 16]) -> [u32; 16] {
    view(unordered, &mut words[..10]);
    words[15] = 0;
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D12::*;

    const LEFT: u32 = 0xdead_beef;

    /// Each kind of view as Direct3D lays it out, every byte written but
    /// what no field of the kind covers.
    #[test]
    fn what_no_field_covers_goes_and_the_fields_stay() {
        fn words<T>(value: &T) -> [u32; 10] {
            assert_eq!(size_of::<T>(), 40);
            // SAFETY: 40 bytes, all written below ([`LEFT`] under each).
            unsafe { std::ptr::from_ref(value).cast::<[u32; 10]>().read_unaligned() }
        }
        // (The kind, and the words of the union its member covers.)
        let shader: [(D3D12_SRV_DIMENSION, usize); 11] = [
            (D3D12_SRV_DIMENSION_BUFFER, 5),
            (D3D12_SRV_DIMENSION_TEXTURE1D, size_of::<D3D12_TEX1D_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURE1DARRAY, size_of::<D3D12_TEX1D_ARRAY_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURE2D, size_of::<D3D12_TEX2D_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURE2DARRAY, size_of::<D3D12_TEX2D_ARRAY_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURE2DMS, 0),
            (D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY, size_of::<D3D12_TEX2DMS_ARRAY_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURE3D, size_of::<D3D12_TEX3D_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURECUBE, size_of::<D3D12_TEXCUBE_SRV>() / 4),
            (D3D12_SRV_DIMENSION_TEXTURECUBEARRAY, size_of::<D3D12_TEXCUBE_ARRAY_SRV>() / 4),
            (D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE, 2),
        ];
        assert_eq!(std::mem::offset_of!(D3D12_SHADER_RESOURCE_VIEW_DESC, Anonymous), 16);
        assert_eq!(size_of::<D3D12_SHADER_RESOURCE_VIEW_DESC>(), 40);
        for (kind, own) in shader {
            let mut given = [LEFT; 10];
            given[1] = kind.0 as u32;
            let mut want = given;
            want[3] = 0;
            want[4 + own..].fill(0);
            assert_eq!(object(false, given), want, "shader view kind {}", kind.0);
        }
        let unordered: [(D3D12_UAV_DIMENSION, usize); 8] = [
            (D3D12_UAV_DIMENSION_BUFFER, 7),
            (D3D12_UAV_DIMENSION_TEXTURE1D, size_of::<D3D12_TEX1D_UAV>() / 4),
            (D3D12_UAV_DIMENSION_TEXTURE1DARRAY, size_of::<D3D12_TEX1D_ARRAY_UAV>() / 4),
            (D3D12_UAV_DIMENSION_TEXTURE2D, size_of::<D3D12_TEX2D_UAV>() / 4),
            (D3D12_UAV_DIMENSION_TEXTURE2DARRAY, size_of::<D3D12_TEX2D_ARRAY_UAV>() / 4),
            (D3D12_UAV_DIMENSION_TEXTURE2DMS, 0),
            (D3D12_UAV_DIMENSION_TEXTURE2DMSARRAY, size_of::<D3D12_TEX2DMS_ARRAY_UAV>() / 4),
            (D3D12_UAV_DIMENSION_TEXTURE3D, size_of::<D3D12_TEX3D_UAV>() / 4),
        ];
        assert_eq!(std::mem::offset_of!(D3D12_UNORDERED_ACCESS_VIEW_DESC, Anonymous), 8);
        assert_eq!(size_of::<D3D12_UNORDERED_ACCESS_VIEW_DESC>(), 40);
        for (kind, own) in unordered {
            let mut given = [LEFT; 10];
            given[1] = kind.0 as u32;
            let mut want = given;
            want[2 + own..].fill(0);
            assert_eq!(object(true, given), want, "unordered view kind {}", kind.0);
        }
        // A whole description made by Direct3D's own types keeps its fields.
        let mut desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: 0x1688,
            ..Default::default()
        };
        desc.Anonymous.Buffer = D3D12_BUFFER_SRV {
            FirstElement: 0x1_0000_0002,
            NumElements: 3,
            StructureByteStride: 4,
            Flags: D3D12_BUFFER_SRV_FLAG_RAW,
        };
        let whole = object(false, words(&desc));
        assert_eq!(whole[..9], [39, 1, 0x1688, 0, 2, 1, 3, 4, 1]);
        assert_eq!(whole[9], 0);
    }

    #[test]
    fn a_resources_padding_goes() {
        assert_eq!(std::mem::offset_of!(D3D12_RESOURCE_DESC, Alignment), 8);
        assert_eq!(std::mem::offset_of!(D3D12_RESOURCE_DESC, Flags), 48);
        assert_eq!(size_of::<D3D12_RESOURCE_DESC>(), 56);
        let mut want = [LEFT; 14];
        (want[1], want[13]) = (0, 0);
        assert_eq!(resource([LEFT; 14]), want);
    }

    /// A kind nothing names, the address and the three words after it stay.
    #[test]
    fn what_is_not_known_stays() {
        let mut words: [u32; 16] = std::array::from_fn(|k| if k < 15 { 100 + k as u32 } else { 0 });
        assert_eq!(placed(false, words), words);
        assert_eq!(placed(true, words), words);
        words[15] = LEFT;
        words[1] = 4;
        let clean = placed(false, words);
        assert_eq!(clean, [100, 4, 102, 0, 104, 105, 106, 107, 0, 0, 110, 111, 112, 113, 114, 0]);
    }
}
