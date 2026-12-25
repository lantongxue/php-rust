extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type AvifInfoStatus = ::core::ffi::c_uint;
pub const kAvifInfoInvalidFile: AvifInfoStatus = 3;
pub const kAvifInfoTooComplex: AvifInfoStatus = 2;
pub const kAvifInfoNotEnoughData: AvifInfoStatus = 1;
pub const kAvifInfoOk: AvifInfoStatus = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoFeatures {
    pub width: uint32_t,
    pub height: uint32_t,
    pub bit_depth: uint32_t,
    pub num_channels: uint32_t,
    pub has_gainmap: uint8_t,
    pub gainmap_item_id: uint8_t,
    pub primary_item_id_location: uint64_t,
    pub primary_item_id_bytes: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalForward {
    pub data: *const uint8_t,
    pub data_size: size_t,
}
pub type skip_stream_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> ()>;
pub type read_stream_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t>;
pub type AvifInfoInternalStatus = ::core::ffi::c_uint;
pub const kInvalid: AvifInfoInternalStatus = 4;
pub const kAborted: AvifInfoInternalStatus = 3;
pub const kTruncated: AvifInfoInternalStatus = 2;
pub const kNotFound: AvifInfoInternalStatus = 1;
pub const kFound: AvifInfoInternalStatus = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalStream {
    pub stream: *mut ::core::ffi::c_void,
    pub read: read_stream_t,
    pub skip: skip_stream_t,
    pub num_read_bytes: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalBox {
    pub size: uint32_t,
    pub type_0: [uint8_t; 4],
    pub version: uint32_t,
    pub flags: uint32_t,
    pub content_size: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalFeatures {
    pub has_primary_item: uint8_t,
    pub has_alpha: uint8_t,
    pub gainmap_property_index: uint8_t,
    pub primary_item_id: uint8_t,
    pub primary_item_features: AvifInfoFeatures,
    pub data_was_skipped: uint8_t,
    pub tone_mapped_item_id: uint8_t,
    pub iinf_parsed: uint8_t,
    pub iref_parsed: uint8_t,
    pub num_tiles: uint8_t,
    pub tiles: [AvifInfoInternalTile; 16],
    pub num_props: uint8_t,
    pub props: [AvifInfoInternalProp; 32],
    pub num_dim_props: uint8_t,
    pub dim_props: [AvifInfoInternalDimProp; 8],
    pub num_chan_props: uint8_t,
    pub chan_props: [AvifInfoInternalChanProp; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalChanProp {
    pub property_index: uint8_t,
    pub bit_depth: uint8_t,
    pub num_channels: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalDimProp {
    pub property_index: uint8_t,
    pub width: uint32_t,
    pub height: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalProp {
    pub property_index: uint8_t,
    pub item_id: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct AvifInfoInternalTile {
    pub tile_item_id: uint8_t,
    pub parent_item_id: uint8_t,
    pub dimg_idx: uint8_t,
}
pub const UINT8_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const AVIFINFO_MAX_NUM_READ_BYTES: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn AvifInfoInternalConvertStatus(
    mut s: AvifInfoInternalStatus,
) -> AvifInfoStatus {
    return (if s as ::core::ffi::c_uint == kFound as ::core::ffi::c_int as ::core::ffi::c_uint {
        kAvifInfoOk as ::core::ffi::c_int
    } else if s as ::core::ffi::c_uint == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint
        || s as ::core::ffi::c_uint == kTruncated as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        kAvifInfoNotEnoughData as ::core::ffi::c_int
    } else if s as ::core::ffi::c_uint == kAborted as ::core::ffi::c_int as ::core::ffi::c_uint {
        kAvifInfoTooComplex as ::core::ffi::c_int
    } else {
        kAvifInfoInvalidFile as ::core::ffi::c_int
    }) as AvifInfoStatus;
}
pub const AVIFINFO_MAX_VALUE: ::core::ffi::c_int = UINT8_MAX;
pub const AVIFINFO_MAX_TILES: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const AVIFINFO_MAX_PROPS: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const AVIFINFO_MAX_FEATURES: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const AVIFINFO_UNDEFINED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn AvifInfoInternalReadBigEndian(
    mut input: *const uint8_t,
    mut num_bytes: uint32_t,
) -> uint32_t {
    let mut value: uint32_t = 0 as uint32_t;
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_bytes {
        value = value << 8 as ::core::ffi::c_int | *input.offset(i as isize) as uint32_t;
        i = i.wrapping_add(1);
    }
    return value;
}
unsafe extern "C" fn AvifInfoInternalRead(
    mut stream: *mut AvifInfoInternalStream,
    mut num_bytes: uint32_t,
    mut data: *mut *const uint8_t,
) -> AvifInfoInternalStatus {
    *data =
        (*stream).read.expect("non-null function pointer")((*stream).stream, num_bytes as size_t);
    if php_zend_type_core::ptr_is_absent((*data).is_null()) {
        return kTruncated;
    }
    (*stream).num_read_bytes = (*stream).num_read_bytes.wrapping_add(num_bytes as uint64_t);
    return kFound;
}
unsafe extern "C" fn AvifInfoInternalSkip(
    mut stream: *mut AvifInfoInternalStream,
    mut num_bytes: uint32_t,
) -> AvifInfoInternalStatus {
    if php_zend_type_core::value_is_positive(num_bytes) {
        if (*stream).skip.is_none() {
            let mut unused: *const uint8_t = ::core::ptr::null::<uint8_t>();
            while num_bytes > AVIFINFO_MAX_NUM_READ_BYTES as uint32_t {
                let status_returned: AvifInfoInternalStatus =
                    AvifInfoInternalRead(stream, 64 as uint32_t, &raw mut unused)
                        as AvifInfoInternalStatus;
                if !(status_returned as ::core::ffi::c_uint
                    == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    return status_returned;
                }
                num_bytes = num_bytes.wrapping_sub(AVIFINFO_MAX_NUM_READ_BYTES as uint32_t);
            }
            return AvifInfoInternalRead(stream, num_bytes, &raw mut unused);
        }
        (*stream).skip.expect("non-null function pointer")((*stream).stream, num_bytes as size_t);
        (*stream).num_read_bytes = (*stream).num_read_bytes.wrapping_add(num_bytes as uint64_t);
    }
    return kFound;
}
unsafe extern "C" fn AvifInfoInternalGetItemFeatures(
    mut f: *mut AvifInfoInternalFeatures,
    mut target_item_id: uint32_t,
    mut tile_depth: uint32_t,
) -> AvifInfoInternalStatus {
    let mut prop_item: uint32_t = 0 as uint32_t;
    while prop_item < (*f).num_props as uint32_t {
        if !((*f).props[prop_item as usize].item_id as uint32_t != target_item_id) {
            let property_index: uint32_t =
                (*f).props[prop_item as usize].property_index as uint32_t;
            if target_item_id == (*f).primary_item_id as uint32_t
                && ((*f).primary_item_features.width == AVIFINFO_UNDEFINED as uint32_t
                    || (*f).primary_item_features.height == AVIFINFO_UNDEFINED as uint32_t)
            {
                let mut i: uint32_t = 0 as uint32_t;
                while i < (*f).num_dim_props as uint32_t {
                    if (*f).dim_props[i as usize].property_index as uint32_t != property_index {
                        i = i.wrapping_add(1);
                    } else {
                        (*f).primary_item_features.width = (*f).dim_props[i as usize].width;
                        (*f).primary_item_features.height = (*f).dim_props[i as usize].height;
                        if (*f).primary_item_features.bit_depth != AVIFINFO_UNDEFINED as uint32_t
                            && (*f).primary_item_features.num_channels
                                != AVIFINFO_UNDEFINED as uint32_t
                        {
                            return kFound;
                        }
                        break;
                    }
                }
            }
            if (*f).primary_item_features.bit_depth == AVIFINFO_UNDEFINED as uint32_t
                || (*f).primary_item_features.num_channels == AVIFINFO_UNDEFINED as uint32_t
            {
                let mut i_0: uint32_t = 0 as uint32_t;
                while i_0 < (*f).num_chan_props as uint32_t {
                    if (*f).chan_props[i_0 as usize].property_index as uint32_t != property_index {
                        i_0 = i_0.wrapping_add(1);
                    } else {
                        (*f).primary_item_features.bit_depth =
                            (*f).chan_props[i_0 as usize].bit_depth as uint32_t;
                        (*f).primary_item_features.num_channels =
                            (*f).chan_props[i_0 as usize].num_channels as uint32_t;
                        if (*f).primary_item_features.width != AVIFINFO_UNDEFINED as uint32_t
                            && (*f).primary_item_features.height != AVIFINFO_UNDEFINED as uint32_t
                        {
                            return kFound;
                        }
                        break;
                    }
                }
            }
        }
        prop_item = prop_item.wrapping_add(1);
    }
    let mut tile: uint32_t = 0 as uint32_t;
    while tile < (*f).num_tiles as uint32_t && tile_depth < 3 as uint32_t {
        if !((*f).tiles[tile as usize].parent_item_id as uint32_t != target_item_id) {
            let status_returned: AvifInfoInternalStatus = AvifInfoInternalGetItemFeatures(
                f,
                (*f).tiles[tile as usize].tile_item_id as uint32_t,
                tile_depth.wrapping_add(1 as uint32_t),
            ) as AvifInfoInternalStatus;
            if !(status_returned as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned;
            }
        }
        tile = tile.wrapping_add(1);
    }
    return kNotFound;
}
unsafe extern "C" fn AvifInfoInternalGetPrimaryItemFeatures(
    mut f: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    if php_zend_type_core::value_is_zero((*f).has_primary_item) {
        return kNotFound;
    }
    if !(php_zend_type_core::value_is_positive((*f).num_dim_props as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*f).num_chan_props as ::core::ffi::c_int))
    {
        return kNotFound;
    }
    if php_zend_type_core::value_is_nonzero((*f).tone_mapped_item_id) {
        let mut tile: uint32_t = 0 as uint32_t;
        while tile < (*f).num_tiles as uint32_t {
            if (*f).tiles[tile as usize].parent_item_id as ::core::ffi::c_int
                == (*f).tone_mapped_item_id as ::core::ffi::c_int
                && (*f).tiles[tile as usize].dimg_idx as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
            {
                (*f).primary_item_features.has_gainmap = 1 as uint8_t;
                (*f).primary_item_features.gainmap_item_id = (*f).tiles[tile as usize].tile_item_id;
                break;
            } else {
                tile = tile.wrapping_add(1);
            }
        }
    }
    if php_zend_type_core::value_is_zero((*f).primary_item_features.has_gainmap)
        && php_zend_type_core::value_is_positive((*f).gainmap_property_index as ::core::ffi::c_int)
    {
        let mut prop_item: uint32_t = 0 as uint32_t;
        while prop_item < (*f).num_props as uint32_t {
            if (*f).props[prop_item as usize].property_index as ::core::ffi::c_int
                == (*f).gainmap_property_index as ::core::ffi::c_int
            {
                (*f).primary_item_features.has_gainmap = 1 as uint8_t;
                (*f).primary_item_features.gainmap_item_id = (*f).props[prop_item as usize].item_id;
                break;
            } else {
                prop_item = prop_item.wrapping_add(1);
            }
        }
    }
    if php_zend_type_core::value_is_zero((*f).primary_item_features.has_gainmap)
        && (php_zend_type_core::value_is_zero((*f).iinf_parsed)
            || php_zend_type_core::value_is_nonzero((*f).tone_mapped_item_id as ::core::ffi::c_int) && php_zend_type_core::value_is_zero((*f).iref_parsed))
    {
        return kNotFound;
    }
    let status_returned: AvifInfoInternalStatus =
        AvifInfoInternalGetItemFeatures(f, (*f).primary_item_id as uint32_t, 0 as uint32_t)
            as AvifInfoInternalStatus;
    if !(status_returned as ::core::ffi::c_uint
        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        return status_returned;
    }
    if php_zend_type_core::value_is_nonzero((*f).has_alpha) {
        (*f).primary_item_features.num_channels =
            (*f).primary_item_features.num_channels.wrapping_add(1);
    }
    return kFound;
}
unsafe extern "C" fn AvifInfoInternalParseBox(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut box_0: *mut AvifInfoInternalBox,
) -> AvifInfoInternalStatus {
    let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut box_header_size: uint32_t = 8 as uint32_t;
    if !(box_header_size <= num_remaining_bytes) {
        return kInvalid;
    }
    let status_returned: AvifInfoInternalStatus =
        AvifInfoInternalRead(stream, 8 as uint32_t, &raw mut data) as AvifInfoInternalStatus;
    if !(status_returned as ::core::ffi::c_uint
        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        return status_returned;
    }
    (*box_0).size =
        AvifInfoInternalReadBigEndian(data, ::core::mem::size_of::<uint32_t>() as uint32_t);
    memcpy(
        &raw mut (*box_0).type_0 as *mut uint8_t as *mut ::core::ffi::c_void,
        data.offset(4 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        4 as size_t,
    );
    if php_zend_type_core::value_is_one((*box_0).size) {
        box_header_size = box_header_size.wrapping_add(8 as uint32_t);
        if !(box_header_size <= num_remaining_bytes) {
            return kInvalid;
        }
        let status_returned_0: AvifInfoInternalStatus =
            AvifInfoInternalRead(stream, 8 as uint32_t, &raw mut data) as AvifInfoInternalStatus;
        if !(status_returned_0 as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned_0;
        }
        if !(AvifInfoInternalReadBigEndian(data, ::core::mem::size_of::<uint32_t>() as uint32_t)
            == 0 as uint32_t)
        {
            return kAborted;
        }
        (*box_0).size = AvifInfoInternalReadBigEndian(
            data.offset(4 as ::core::ffi::c_int as isize),
            ::core::mem::size_of::<uint32_t>() as uint32_t,
        );
    } else if php_zend_type_core::value_is_zero((*box_0).size) {
        if !(nesting_level == 0 as ::core::ffi::c_int) {
            return kInvalid;
        }
        (*box_0).size = num_remaining_bytes;
    }
    if !((*box_0).size >= box_header_size) {
        return kInvalid;
    }
    if !((*box_0).size <= num_remaining_bytes) {
        return kInvalid;
    }
    let has_fullbox_header: ::core::ffi::c_int = (memcmp(
        &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
        b"meta\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"pitm\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ipma\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ispe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"pixi\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"iref\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"auxC\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"iinf\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"infe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(has_fullbox_header) {
        box_header_size = box_header_size.wrapping_add(4 as uint32_t);
    }
    if !((*box_0).size >= box_header_size) {
        return kInvalid;
    }
    (*box_0).content_size = (*box_0).size.wrapping_sub(box_header_size);
    if nesting_level != 0 as ::core::ffi::c_int
        || memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ftyp\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) != 0
    {
        *num_parsed_boxes = (*num_parsed_boxes).wrapping_add(1);
        if !(*num_parsed_boxes < 4096 as uint32_t) {
            return kAborted;
        }
    }
    (*box_0).version = 0 as uint32_t;
    (*box_0).flags = 0 as uint32_t;
    if php_zend_type_core::value_is_nonzero(has_fullbox_header) {
        let status_returned_1: AvifInfoInternalStatus =
            AvifInfoInternalRead(stream, 4 as uint32_t, &raw mut data) as AvifInfoInternalStatus;
        if !(status_returned_1 as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned_1;
        }
        (*box_0).version = AvifInfoInternalReadBigEndian(data, 1 as uint32_t);
        (*box_0).flags = AvifInfoInternalReadBigEndian(
            data.offset(1 as ::core::ffi::c_int as isize),
            3 as uint32_t,
        );
        let is_parsable: uint32_t = (memcmp(
            &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"meta\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
            && php_zend_type_core::value_is_nonpositive((*box_0).version)
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"pitm\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && (*box_0).version <= 1 as uint32_t
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"ipma\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && (*box_0).version <= 1 as uint32_t
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"ispe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && php_zend_type_core::value_is_nonpositive((*box_0).version)
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"pixi\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && php_zend_type_core::value_is_nonpositive((*box_0).version)
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"iref\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && (*box_0).version <= 1 as uint32_t
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"auxC\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && php_zend_type_core::value_is_nonpositive((*box_0).version)
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"iinf\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && (*box_0).version <= 1 as uint32_t
            || memcmp(
                &raw mut (*box_0).type_0 as *mut uint8_t as *const ::core::ffi::c_void,
                b"infe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                && (*box_0).version >= 2 as uint32_t
                && (*box_0).version <= 3 as uint32_t)
            as ::core::ffi::c_int as uint32_t;
        if php_zend_type_core::value_is_zero(is_parsable) {
            memcpy(
                &raw mut (*box_0).type_0 as *mut uint8_t as *mut ::core::ffi::c_void,
                b"skip\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            );
        }
    }
    return kFound;
}
unsafe extern "C" fn ParseIpco(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    let mut box_index: uint32_t = 1 as uint32_t;
    loop {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            nesting_level,
            stream,
            num_remaining_bytes,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ispe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(box_0.content_size >= 8 as uint32_t) {
                return kInvalid;
            }
            let status_returned_0: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 8 as uint32_t, &raw mut data)
                    as AvifInfoInternalStatus;
            if !(status_returned_0 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_0;
            }
            let width: uint32_t = AvifInfoInternalReadBigEndian(
                data.offset(0 as ::core::ffi::c_int as isize),
                4 as uint32_t,
            ) as uint32_t;
            let height: uint32_t = AvifInfoInternalReadBigEndian(
                data.offset(4 as ::core::ffi::c_int as isize),
                4 as uint32_t,
            ) as uint32_t;
            if !(php_zend_type_core::value_is_nonzero(width) && php_zend_type_core::value_is_nonzero(height)) {
                return kInvalid;
            }
            if ((*features).num_dim_props as ::core::ffi::c_int) < AVIFINFO_MAX_FEATURES
                && box_index <= AVIFINFO_MAX_VALUE as uint32_t
            {
                (*features).dim_props[(*features).num_dim_props as usize].property_index =
                    box_index as uint8_t;
                (*features).dim_props[(*features).num_dim_props as usize].width = width;
                (*features).dim_props[(*features).num_dim_props as usize].height = height;
                (*features).num_dim_props = (*features).num_dim_props.wrapping_add(1);
            } else {
                (*features).data_was_skipped = 1 as uint8_t;
            }
            let status_returned_1: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(8 as uint32_t))
                    as AvifInfoInternalStatus;
            if !(status_returned_1 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_1;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"pixi\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let mut data_0: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(box_0.content_size >= 1 as uint32_t) {
                return kInvalid;
            }
            let status_returned_2: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 1 as uint32_t, &raw mut data_0)
                    as AvifInfoInternalStatus;
            if !(status_returned_2 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_2;
            }
            let num_channels: uint32_t = AvifInfoInternalReadBigEndian(
                data_0.offset(0 as ::core::ffi::c_int as isize),
                1 as uint32_t,
            ) as uint32_t;
            if !(num_channels >= 1 as uint32_t) {
                return kInvalid;
            }
            if !(box_0.content_size >= (1 as uint32_t).wrapping_add(num_channels)) {
                return kInvalid;
            }
            let status_returned_3: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 1 as uint32_t, &raw mut data_0)
                    as AvifInfoInternalStatus;
            if !(status_returned_3 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_3;
            }
            let bit_depth: uint32_t =
                AvifInfoInternalReadBigEndian(data_0, 1 as uint32_t) as uint32_t;
            if !(bit_depth >= 1 as uint32_t) {
                return kInvalid;
            }
            let mut i: uint32_t = 1 as uint32_t;
            while i < num_channels {
                let status_returned_4: AvifInfoInternalStatus =
                    AvifInfoInternalRead(stream, 1 as uint32_t, &raw mut data_0)
                        as AvifInfoInternalStatus;
                if !(status_returned_4 as ::core::ffi::c_uint
                    == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    return status_returned_4;
                }
                if !(AvifInfoInternalReadBigEndian(data_0, 1 as uint32_t) == bit_depth) {
                    return kInvalid;
                }
                if !(i <= 32 as uint32_t) {
                    return kAborted;
                }
                i = i.wrapping_add(1);
            }
            if ((*features).num_chan_props as ::core::ffi::c_int) < AVIFINFO_MAX_FEATURES
                && box_index <= AVIFINFO_MAX_VALUE as uint32_t
                && bit_depth <= AVIFINFO_MAX_VALUE as uint32_t
                && num_channels <= AVIFINFO_MAX_VALUE as uint32_t
            {
                (*features).chan_props[(*features).num_chan_props as usize].property_index =
                    box_index as uint8_t;
                (*features).chan_props[(*features).num_chan_props as usize].bit_depth =
                    bit_depth as uint8_t;
                (*features).chan_props[(*features).num_chan_props as usize].num_channels =
                    num_channels as uint8_t;
                (*features).num_chan_props = (*features).num_chan_props.wrapping_add(1);
            } else {
                (*features).data_was_skipped = 1 as uint8_t;
            }
            let status_returned_5: AvifInfoInternalStatus = AvifInfoInternalSkip(
                stream,
                box_0
                    .content_size
                    .wrapping_sub((1 as uint32_t).wrapping_add(num_channels)),
            ) as AvifInfoInternalStatus;
            if !(status_returned_5 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_5;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"av1C\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let mut data_1: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(box_0.content_size >= 3 as uint32_t) {
                return kInvalid;
            }
            let status_returned_6: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 3 as uint32_t, &raw mut data_1)
                    as AvifInfoInternalStatus;
            if !(status_returned_6 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_6;
            }
            let high_bitdepth: ::core::ffi::c_int =
                (*data_1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0x40 as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
            let twelve_bit: ::core::ffi::c_int =
                (*data_1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0x20 as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
            let monochrome: ::core::ffi::c_int =
                (*data_1.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 0x10 as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
            if php_zend_type_core::value_is_nonzero(twelve_bit) {
                if php_zend_type_core::value_is_zero(high_bitdepth) {
                    return kInvalid;
                }
            }
            if ((*features).num_chan_props as ::core::ffi::c_int) < AVIFINFO_MAX_FEATURES
                && box_index <= AVIFINFO_MAX_VALUE as uint32_t
            {
                (*features).chan_props[(*features).num_chan_props as usize].property_index =
                    box_index as uint8_t;
                (*features).chan_props[(*features).num_chan_props as usize].bit_depth =
                    (if php_zend_type_core::value_is_nonzero(high_bitdepth) {
                        if php_zend_type_core::value_is_nonzero(twelve_bit) {
                            12 as ::core::ffi::c_int
                        } else {
                            10 as ::core::ffi::c_int
                        }
                    } else {
                        8 as ::core::ffi::c_int
                    }) as uint8_t;
                (*features).chan_props[(*features).num_chan_props as usize].num_channels =
                    (if php_zend_type_core::value_is_nonzero(monochrome) {
                        1 as ::core::ffi::c_int
                    } else {
                        3 as ::core::ffi::c_int
                    }) as uint8_t;
                (*features).num_chan_props = (*features).num_chan_props.wrapping_add(1);
            } else {
                (*features).data_was_skipped = 1 as uint8_t;
            }
            let status_returned_7: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(3 as uint32_t))
                    as AvifInfoInternalStatus;
            if !(status_returned_7 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_7;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"auxC\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let mut kAlphaStr: *const ::core::ffi::c_char =
                b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha\0" as *const u8
                    as *const ::core::ffi::c_char;
            let kAlphaStrLength: uint32_t = 44 as uint32_t;
            let mut kGainmapStr: *const ::core::ffi::c_char =
                b"urn:com:photo:aux:hdrgainmap\0" as *const u8 as *const ::core::ffi::c_char;
            let kGainmapStrLength: uint32_t = 29 as uint32_t;
            let mut num_read_bytes: uint32_t = 0 as uint32_t;
            if box_0.content_size >= kGainmapStrLength {
                let mut data_2: *const uint8_t = ::core::ptr::null::<uint8_t>();
                let status_returned_8: AvifInfoInternalStatus =
                    AvifInfoInternalRead(stream, kGainmapStrLength, &raw mut data_2)
                        as AvifInfoInternalStatus;
                if !(status_returned_8 as ::core::ffi::c_uint
                    == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    return status_returned_8;
                }
                num_read_bytes = kGainmapStrLength;
                let aux_type: *const ::core::ffi::c_char = data_2 as *const ::core::ffi::c_char;
                if strcmp(aux_type, kGainmapStr) == 0 as ::core::ffi::c_int {
                    if box_index <= AVIFINFO_MAX_VALUE as uint32_t {
                        (*features).gainmap_property_index = box_index as uint8_t;
                    } else {
                        (*features).data_was_skipped = 1 as uint8_t;
                    }
                } else if box_0.content_size >= kAlphaStrLength
                    && memcmp(
                        aux_type as *const ::core::ffi::c_void,
                        kAlphaStr as *const ::core::ffi::c_void,
                        kGainmapStrLength as size_t,
                    ) == 0 as ::core::ffi::c_int
                {
                    let mut data2: *const uint8_t = ::core::ptr::null::<uint8_t>();
                    let kEndLength: uint32_t = kAlphaStrLength.wrapping_sub(kGainmapStrLength);
                    let status_returned_9: AvifInfoInternalStatus =
                        AvifInfoInternalRead(stream, kEndLength, &raw mut data2)
                            as AvifInfoInternalStatus;
                    if !(status_returned_9 as ::core::ffi::c_uint
                        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        return status_returned_9;
                    }
                    num_read_bytes = kAlphaStrLength;
                    if strcmp(
                        data2 as *const ::core::ffi::c_char,
                        kAlphaStr.offset(kGainmapStrLength as isize) as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        (*features).has_alpha = 1 as uint8_t;
                    }
                }
            }
            let status_returned_10: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(num_read_bytes))
                    as AvifInfoInternalStatus;
            if !(status_returned_10 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_10;
            }
        } else {
            let status_returned_11: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_11 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_11;
            }
        }
        box_index = box_index.wrapping_add(1);
        num_remaining_bytes = num_remaining_bytes.wrapping_sub(box_0.size);
        if !(php_zend_type_core::value_is_positive(num_remaining_bytes)) {
            break;
        }
    }
    return kNotFound;
}
unsafe extern "C" fn ParseIprp(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    loop {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            nesting_level,
            stream,
            num_remaining_bytes,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ipco\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let status_returned_0: AvifInfoInternalStatus = ParseIpco(
                nesting_level + 1 as ::core::ffi::c_int,
                stream,
                box_0.content_size,
                num_parsed_boxes,
                features,
            ) as AvifInfoInternalStatus;
            if !(status_returned_0 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_0;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"ipma\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let mut num_read_bytes: uint32_t = 4 as uint32_t;
            let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(box_0.content_size >= num_read_bytes) {
                return kInvalid;
            }
            let status_returned_1: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 4 as uint32_t, &raw mut data)
                    as AvifInfoInternalStatus;
            if !(status_returned_1 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_1;
            }
            let entry_count: uint32_t =
                AvifInfoInternalReadBigEndian(data, 4 as uint32_t) as uint32_t;
            let id_num_bytes: uint32_t = (if box_0.version < 1 as uint32_t {
                2 as ::core::ffi::c_int
            } else {
                4 as ::core::ffi::c_int
            }) as uint32_t;
            let index_num_bytes: uint32_t = (if box_0.flags & 1 as uint32_t != 0 {
                2 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as uint32_t;
            let essential_bit_mask: uint32_t = (if box_0.flags & 1 as uint32_t != 0 {
                0x8000 as ::core::ffi::c_int
            } else {
                0x80 as ::core::ffi::c_int
            }) as uint32_t;
            let mut entry: uint32_t = 0 as uint32_t;
            while entry < entry_count {
                if entry >= AVIFINFO_MAX_PROPS as uint32_t
                    || (*features).num_props as ::core::ffi::c_int >= AVIFINFO_MAX_PROPS
                {
                    (*features).data_was_skipped = 1 as uint8_t;
                    break;
                } else {
                    num_read_bytes =
                        num_read_bytes.wrapping_add(id_num_bytes.wrapping_add(1 as uint32_t));
                    if !(box_0.content_size >= num_read_bytes) {
                        return kInvalid;
                    }
                    let status_returned_2: AvifInfoInternalStatus = AvifInfoInternalRead(
                        stream,
                        id_num_bytes.wrapping_add(1 as uint32_t),
                        &raw mut data,
                    )
                        as AvifInfoInternalStatus;
                    if !(status_returned_2 as ::core::ffi::c_uint
                        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        return status_returned_2;
                    }
                    let item_id: uint32_t =
                        AvifInfoInternalReadBigEndian(data, id_num_bytes) as uint32_t;
                    let association_count: uint32_t = AvifInfoInternalReadBigEndian(
                        data.offset(id_num_bytes as isize),
                        1 as uint32_t,
                    ) as uint32_t;
                    let mut property: uint32_t = 0;
                    property = 0 as uint32_t;
                    while property < association_count {
                        if property >= AVIFINFO_MAX_PROPS as uint32_t
                            || (*features).num_props as ::core::ffi::c_int >= AVIFINFO_MAX_PROPS
                        {
                            (*features).data_was_skipped = 1 as uint8_t;
                            break;
                        } else {
                            num_read_bytes = num_read_bytes.wrapping_add(index_num_bytes);
                            if !(box_0.content_size >= num_read_bytes) {
                                return kInvalid;
                            }
                            let status_returned_3: AvifInfoInternalStatus =
                                AvifInfoInternalRead(stream, index_num_bytes, &raw mut data)
                                    as AvifInfoInternalStatus;
                            if !(status_returned_3 as ::core::ffi::c_uint
                                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                            {
                                return status_returned_3;
                            }
                            let value: uint32_t =
                                AvifInfoInternalReadBigEndian(data, index_num_bytes) as uint32_t;
                            let property_index: uint32_t = value & !essential_bit_mask;
                            if property_index <= AVIFINFO_MAX_VALUE as uint32_t
                                && item_id <= AVIFINFO_MAX_VALUE as uint32_t
                            {
                                (*features).props[(*features).num_props as usize].property_index =
                                    property_index as uint8_t;
                                (*features).props[(*features).num_props as usize].item_id =
                                    item_id as uint8_t;
                                (*features).num_props = (*features).num_props.wrapping_add(1);
                            } else {
                                (*features).data_was_skipped = 1 as uint8_t;
                            }
                            property = property.wrapping_add(1);
                        }
                    }
                    if property < association_count {
                        break;
                    }
                    entry = entry.wrapping_add(1);
                }
            }
            let status_returned_4: AvifInfoInternalStatus =
                AvifInfoInternalGetPrimaryItemFeatures(features) as AvifInfoInternalStatus;
            if !(status_returned_4 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_4;
            }
            let status_returned_5: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(num_read_bytes))
                    as AvifInfoInternalStatus;
            if !(status_returned_5 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_5;
            }
        } else {
            let status_returned_6: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_6 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_6;
            }
        }
        num_remaining_bytes = num_remaining_bytes.wrapping_sub(box_0.size);
        if !(php_zend_type_core::value_is_nonzero(num_remaining_bytes)) {
            break;
        }
    }
    return kNotFound;
}
unsafe extern "C" fn ParseIref(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    (*features).iref_parsed = 1 as uint8_t;
    while php_zend_type_core::value_is_positive(num_remaining_bytes) {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            nesting_level,
            stream,
            num_remaining_bytes,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"dimg\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let num_bytes_per_id: uint32_t = (if php_zend_type_core::value_is_zero(box_0.version) {
                2 as ::core::ffi::c_int
            } else {
                4 as ::core::ffi::c_int
            }) as uint32_t;
            let mut num_read_bytes: uint32_t = num_bytes_per_id.wrapping_add(2 as uint32_t);
            let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(box_0.content_size >= num_read_bytes) {
                return kInvalid;
            }
            let status_returned_0: AvifInfoInternalStatus = AvifInfoInternalRead(
                stream,
                num_bytes_per_id.wrapping_add(2 as uint32_t),
                &raw mut data,
            ) as AvifInfoInternalStatus;
            if !(status_returned_0 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_0;
            }
            let from_item_id: uint32_t =
                AvifInfoInternalReadBigEndian(data, num_bytes_per_id) as uint32_t;
            let reference_count: uint32_t = AvifInfoInternalReadBigEndian(
                data.offset(num_bytes_per_id as isize),
                2 as uint32_t,
            ) as uint32_t;
            let mut i: uint32_t = 0 as uint32_t;
            while i < reference_count {
                if i >= AVIFINFO_MAX_TILES as uint32_t {
                    (*features).data_was_skipped = 1 as uint8_t;
                    break;
                } else {
                    num_read_bytes = num_read_bytes.wrapping_add(num_bytes_per_id);
                    if !(box_0.content_size >= num_read_bytes) {
                        return kInvalid;
                    }
                    let status_returned_1: AvifInfoInternalStatus =
                        AvifInfoInternalRead(stream, num_bytes_per_id, &raw mut data)
                            as AvifInfoInternalStatus;
                    if !(status_returned_1 as ::core::ffi::c_uint
                        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        return status_returned_1;
                    }
                    let to_item_id: uint32_t =
                        AvifInfoInternalReadBigEndian(data, num_bytes_per_id) as uint32_t;
                    if from_item_id <= AVIFINFO_MAX_VALUE as uint32_t
                        && to_item_id <= AVIFINFO_MAX_VALUE as uint32_t
                        && ((*features).num_tiles as ::core::ffi::c_int) < AVIFINFO_MAX_TILES
                    {
                        (*features).tiles[(*features).num_tiles as usize].tile_item_id =
                            to_item_id as uint8_t;
                        (*features).tiles[(*features).num_tiles as usize].parent_item_id =
                            from_item_id as uint8_t;
                        (*features).tiles[(*features).num_tiles as usize].dimg_idx = i as uint8_t;
                        (*features).num_tiles = (*features).num_tiles.wrapping_add(1);
                    } else {
                        (*features).data_was_skipped = 1 as uint8_t;
                    }
                    i = i.wrapping_add(1);
                }
            }
            let status_returned_2: AvifInfoInternalStatus =
                AvifInfoInternalGetPrimaryItemFeatures(features) as AvifInfoInternalStatus;
            if !(status_returned_2 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_2;
            }
            let status_returned_3: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(num_read_bytes))
                    as AvifInfoInternalStatus;
            if !(status_returned_3 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_3;
            }
        } else {
            let status_returned_4: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_4 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_4;
            }
        }
        num_remaining_bytes = num_remaining_bytes.wrapping_sub(box_0.size);
    }
    return kNotFound;
}
unsafe extern "C" fn ParseIinf(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut box_version: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    (*features).iinf_parsed = 1 as uint8_t;
    let num_bytes_per_entry_count: uint32_t = (if php_zend_type_core::value_is_zero(box_version) {
        2 as ::core::ffi::c_int
    } else {
        4 as ::core::ffi::c_int
    }) as uint32_t;
    if !(num_bytes_per_entry_count <= num_remaining_bytes) {
        return kInvalid;
    }
    let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let status_returned: AvifInfoInternalStatus =
        AvifInfoInternalRead(stream, num_bytes_per_entry_count, &raw mut data)
            as AvifInfoInternalStatus;
    if !(status_returned as ::core::ffi::c_uint
        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        return status_returned;
    }
    num_remaining_bytes = num_remaining_bytes.wrapping_sub(num_bytes_per_entry_count);
    let entry_count: uint32_t =
        AvifInfoInternalReadBigEndian(data, num_bytes_per_entry_count) as uint32_t;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < entry_count {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned_0: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            nesting_level,
            stream,
            num_remaining_bytes,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned_0 as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned_0;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"infe\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let num_bytes_per_id: uint32_t = (if box_0.version == 2 as uint32_t {
                2 as ::core::ffi::c_int
            } else {
                4 as ::core::ffi::c_int
            }) as uint32_t;
            let mut data_0: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(num_bytes_per_id
                .wrapping_add(2 as uint32_t)
                .wrapping_add(4 as uint32_t)
                <= box_0.content_size)
            {
                return kInvalid;
            }
            let status_returned_1: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, num_bytes_per_id, &raw mut data_0)
                    as AvifInfoInternalStatus;
            if !(status_returned_1 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_1;
            }
            let item_id: uint32_t =
                AvifInfoInternalReadBigEndian(data_0, num_bytes_per_id) as uint32_t;
            let status_returned_2: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, 2 as uint32_t) as AvifInfoInternalStatus;
            if !(status_returned_2 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_2;
            }
            let mut item_type: *const uint8_t = ::core::ptr::null::<uint8_t>();
            let status_returned_3: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, 4 as uint32_t, &raw mut item_type)
                    as AvifInfoInternalStatus;
            if !(status_returned_3 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_3;
            }
            if memcmp(
                item_type as *const ::core::ffi::c_void,
                b"tmap\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
            {
                if item_id <= AVIFINFO_MAX_VALUE as uint32_t {
                    (*features).tone_mapped_item_id = item_id as uint8_t;
                } else {
                    (*features).data_was_skipped = 1 as uint8_t;
                }
            }
            let status_returned_4: AvifInfoInternalStatus = AvifInfoInternalSkip(
                stream,
                box_0.content_size.wrapping_sub(
                    num_bytes_per_id
                        .wrapping_add(2 as uint32_t)
                        .wrapping_add(4 as uint32_t),
                ),
            ) as AvifInfoInternalStatus;
            if !(status_returned_4 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_4;
            }
        } else {
            let status_returned_5: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_5 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_5;
            }
        }
        num_remaining_bytes = num_remaining_bytes.wrapping_sub(box_0.size);
        if php_zend_type_core::value_is_zero(num_remaining_bytes) {
            break;
        }
        i += 1;
    }
    return kNotFound;
}
unsafe extern "C" fn ParseMeta(
    mut nesting_level: ::core::ffi::c_int,
    mut stream: *mut AvifInfoInternalStream,
    mut num_remaining_bytes: uint32_t,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    loop {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            nesting_level,
            stream,
            num_remaining_bytes,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"pitm\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let num_bytes_per_id: uint32_t = (if php_zend_type_core::value_is_zero(box_0.version) {
                2 as ::core::ffi::c_int
            } else {
                4 as ::core::ffi::c_int
            }) as uint32_t;
            let primary_item_id_location: uint64_t = (*stream).num_read_bytes;
            let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
            if !(num_bytes_per_id <= num_remaining_bytes) {
                return kInvalid;
            }
            let status_returned_0: AvifInfoInternalStatus =
                AvifInfoInternalRead(stream, num_bytes_per_id, &raw mut data)
                    as AvifInfoInternalStatus;
            if !(status_returned_0 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_0;
            }
            let primary_item_id: uint32_t =
                AvifInfoInternalReadBigEndian(data, num_bytes_per_id) as uint32_t;
            if !(primary_item_id <= 255 as uint32_t) {
                return kAborted;
            }
            (*features).has_primary_item = 1 as uint8_t;
            (*features).primary_item_id = primary_item_id as uint8_t;
            (*features).primary_item_features.primary_item_id_location = primary_item_id_location;
            (*features).primary_item_features.primary_item_id_bytes = num_bytes_per_id as uint8_t;
            let status_returned_1: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size.wrapping_sub(num_bytes_per_id))
                    as AvifInfoInternalStatus;
            if !(status_returned_1 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_1;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"iprp\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let status_returned_2: AvifInfoInternalStatus = ParseIprp(
                nesting_level + 1 as ::core::ffi::c_int,
                stream,
                box_0.content_size,
                num_parsed_boxes,
                features,
            ) as AvifInfoInternalStatus;
            if !(status_returned_2 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_2;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"iref\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let status_returned_3: AvifInfoInternalStatus = ParseIref(
                nesting_level + 1 as ::core::ffi::c_int,
                stream,
                box_0.content_size,
                num_parsed_boxes,
                features,
            ) as AvifInfoInternalStatus;
            if !(status_returned_3 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_3;
            }
        } else if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"iinf\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            let status_returned_4: AvifInfoInternalStatus = ParseIinf(
                nesting_level + 1 as ::core::ffi::c_int,
                stream,
                box_0.content_size,
                box_0.version,
                num_parsed_boxes,
                features,
            ) as AvifInfoInternalStatus;
            if !(status_returned_4 as ::core::ffi::c_uint
                == kNotFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_4;
            }
        } else {
            let status_returned_5: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_5 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_5;
            }
        }
        num_remaining_bytes = num_remaining_bytes.wrapping_sub(box_0.size);
        if !(php_zend_type_core::value_is_nonzero(num_remaining_bytes)) {
            break;
        }
    }
    return (if php_zend_type_core::value_is_nonzero((*features).data_was_skipped as ::core::ffi::c_int) {
        kAborted as ::core::ffi::c_int
    } else {
        kInvalid as ::core::ffi::c_int
    }) as AvifInfoInternalStatus;
}
unsafe extern "C" fn ParseFtyp(mut stream: *mut AvifInfoInternalStream) -> AvifInfoInternalStatus {
    let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
        size: 0,
        type_0: [0; 4],
        version: 0,
        flags: 0,
        content_size: 0,
    };
    let mut num_parsed_boxes: uint32_t = 0 as uint32_t;
    let nesting_level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
        nesting_level,
        stream,
        4294967295 as uint32_t,
        &raw mut num_parsed_boxes,
        &raw mut box_0,
    ) as AvifInfoInternalStatus;
    if !(status_returned as ::core::ffi::c_uint
        == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        return status_returned;
    }
    if memcmp(
        &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
        b"ftyp\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        4 as size_t,
    ) != 0
    {
        return kInvalid;
    }
    if !(box_0.content_size >= 8 as uint32_t) {
        return kInvalid;
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i.wrapping_add(4 as uint32_t) <= box_0.content_size {
        let mut data: *const uint8_t = ::core::ptr::null::<uint8_t>();
        let status_returned_0: AvifInfoInternalStatus =
            AvifInfoInternalRead(stream, 4 as uint32_t, &raw mut data) as AvifInfoInternalStatus;
        if !(status_returned_0 as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned_0;
        }
        if !(i == 4 as uint32_t) {
            if memcmp(
                data as *const ::core::ffi::c_void,
                b"avif\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
                || memcmp(
                    data as *const ::core::ffi::c_void,
                    b"avis\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
            {
                let status_returned_1: AvifInfoInternalStatus = AvifInfoInternalSkip(
                    stream,
                    box_0
                        .content_size
                        .wrapping_sub(i.wrapping_add(4 as uint32_t)),
                )
                    as AvifInfoInternalStatus;
                if !(status_returned_1 as ::core::ffi::c_uint
                    == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    return status_returned_1;
                }
                return kFound;
            }
            if !(i <= (32 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as uint32_t) {
                return kAborted;
            }
        }
        i = i.wrapping_add(4 as uint32_t);
    }
    return kInvalid;
}
unsafe extern "C" fn ParseFile(
    mut stream: *mut AvifInfoInternalStream,
    mut num_parsed_boxes: *mut uint32_t,
    mut features: *mut AvifInfoInternalFeatures,
) -> AvifInfoInternalStatus {
    loop {
        let mut box_0: AvifInfoInternalBox = AvifInfoInternalBox {
            size: 0,
            type_0: [0; 4],
            version: 0,
            flags: 0,
            content_size: 0,
        };
        let status_returned: AvifInfoInternalStatus = AvifInfoInternalParseBox(
            0 as ::core::ffi::c_int,
            stream,
            4294967295 as uint32_t,
            num_parsed_boxes,
            &raw mut box_0,
        ) as AvifInfoInternalStatus;
        if !(status_returned as ::core::ffi::c_uint
            == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            return status_returned;
        }
        if memcmp(
            &raw mut box_0.type_0 as *mut uint8_t as *const ::core::ffi::c_void,
            b"meta\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            4 as size_t,
        ) == 0
        {
            return ParseMeta(
                1 as ::core::ffi::c_int,
                stream,
                box_0.content_size,
                num_parsed_boxes,
                features,
            );
        } else {
            let status_returned_0: AvifInfoInternalStatus =
                AvifInfoInternalSkip(stream, box_0.content_size) as AvifInfoInternalStatus;
            if !(status_returned_0 as ::core::ffi::c_uint
                == kFound as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                return status_returned_0;
            }
        }
    }
}
unsafe extern "C" fn AvifInfoInternalForwardRead(
    mut stream: *mut ::core::ffi::c_void,
    mut num_bytes: size_t,
) -> *const uint8_t {
    let mut forward: *mut AvifInfoInternalForward = stream as *mut AvifInfoInternalForward;
    if num_bytes > (*forward).data_size {
        return ::core::ptr::null::<uint8_t>();
    }
    let mut data: *const uint8_t = (*forward).data;
    (*forward).data = (*forward).data.offset(num_bytes as isize);
    (*forward).data_size = (*forward).data_size.wrapping_sub(num_bytes);
    return data;
}
unsafe extern "C" fn AvifInfoInternalForwardSkip(
    mut stream: *mut ::core::ffi::c_void,
    mut num_bytes: size_t,
) {
    let mut forward: *mut AvifInfoInternalForward = stream as *mut AvifInfoInternalForward;
    if num_bytes > (*forward).data_size {
        num_bytes = (*forward).data_size;
    }
    (*forward).data = (*forward).data.offset(num_bytes as isize);
    (*forward).data_size = (*forward).data_size.wrapping_sub(num_bytes);
}
#[no_mangle]
pub unsafe extern "C" fn AvifInfoIdentify(
    mut data: *const uint8_t,
    mut data_size: size_t,
) -> AvifInfoStatus {
    let mut stream: AvifInfoInternalForward = AvifInfoInternalForward {
        data: ::core::ptr::null::<uint8_t>(),
        data_size: 0,
    };
    stream.data = data;
    stream.data_size = data_size;
    return AvifInfoIdentifyStream(
        &raw mut stream as *mut ::core::ffi::c_void,
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            None
        } else {
            Some(
                AvifInfoInternalForwardRead
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t,
            )
        },
        Some(
            AvifInfoInternalForwardSkip
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> (),
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn AvifInfoGetFeatures(
    mut data: *const uint8_t,
    mut data_size: size_t,
    mut features: *mut AvifInfoFeatures,
) -> AvifInfoStatus {
    let status: AvifInfoStatus = AvifInfoIdentify(data, data_size) as AvifInfoStatus;
    if status as ::core::ffi::c_uint != kAvifInfoOk as ::core::ffi::c_int as ::core::ffi::c_uint {
        if php_zend_type_core::ptr_is_present(features.is_null()) {
            memset(
                features as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<AvifInfoFeatures>() as size_t,
            );
        }
        return status;
    }
    let mut stream: AvifInfoInternalForward = AvifInfoInternalForward {
        data: ::core::ptr::null::<uint8_t>(),
        data_size: 0,
    };
    stream.data = data;
    stream.data_size = data_size;
    return AvifInfoGetFeaturesStream(
        &raw mut stream as *mut ::core::ffi::c_void,
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            None
        } else {
            Some(
                AvifInfoInternalForwardRead
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *const uint8_t,
            )
        },
        Some(
            AvifInfoInternalForwardSkip
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> (),
        ),
        features,
    );
}
#[no_mangle]
pub unsafe extern "C" fn AvifInfoIdentifyStream(
    mut stream: *mut ::core::ffi::c_void,
    mut read: read_stream_t,
    mut skip: skip_stream_t,
) -> AvifInfoStatus {
    if read.is_none() {
        return kAvifInfoNotEnoughData;
    }
    let mut internal_stream: AvifInfoInternalStream = AvifInfoInternalStream {
        stream: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        read: None,
        skip: None,
        num_read_bytes: 0,
    };
    internal_stream.stream = stream;
    internal_stream.read = read;
    internal_stream.skip = skip;
    internal_stream.num_read_bytes = 0 as uint64_t;
    return AvifInfoInternalConvertStatus(ParseFtyp(&raw mut internal_stream));
}
#[no_mangle]
pub unsafe extern "C" fn AvifInfoGetFeaturesStream(
    mut stream: *mut ::core::ffi::c_void,
    mut read: read_stream_t,
    mut skip: skip_stream_t,
    mut features: *mut AvifInfoFeatures,
) -> AvifInfoStatus {
    if php_zend_type_core::ptr_is_present(features.is_null()) {
        memset(
            features as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<AvifInfoFeatures>() as size_t,
        );
    }
    if read.is_none() {
        return kAvifInfoNotEnoughData;
    }
    let mut internal_stream: AvifInfoInternalStream = AvifInfoInternalStream {
        stream: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        read: None,
        skip: None,
        num_read_bytes: 0,
    };
    internal_stream.stream = stream;
    internal_stream.read = read;
    internal_stream.skip = skip;
    internal_stream.num_read_bytes = 0 as uint64_t;
    let mut num_parsed_boxes: uint32_t = 0 as uint32_t;
    let mut internal_features: AvifInfoInternalFeatures = AvifInfoInternalFeatures {
        has_primary_item: 0,
        has_alpha: 0,
        gainmap_property_index: 0,
        primary_item_id: 0,
        primary_item_features: AvifInfoFeatures {
            width: 0,
            height: 0,
            bit_depth: 0,
            num_channels: 0,
            has_gainmap: 0,
            gainmap_item_id: 0,
            primary_item_id_location: 0,
            primary_item_id_bytes: 0,
        },
        data_was_skipped: 0,
        tone_mapped_item_id: 0,
        iinf_parsed: 0,
        iref_parsed: 0,
        num_tiles: 0,
        tiles: [AvifInfoInternalTile {
            tile_item_id: 0,
            parent_item_id: 0,
            dimg_idx: 0,
        }; 16],
        num_props: 0,
        props: [AvifInfoInternalProp {
            property_index: 0,
            item_id: 0,
        }; 32],
        num_dim_props: 0,
        dim_props: [AvifInfoInternalDimProp {
            property_index: 0,
            width: 0,
            height: 0,
        }; 8],
        num_chan_props: 0,
        chan_props: [AvifInfoInternalChanProp {
            property_index: 0,
            bit_depth: 0,
            num_channels: 0,
        }; 8],
    };
    memset(
        &raw mut internal_features as *mut ::core::ffi::c_void,
        AVIFINFO_UNDEFINED,
        ::core::mem::size_of::<AvifInfoInternalFeatures>() as size_t,
    );
    let status: AvifInfoInternalStatus = ParseFile(
        &raw mut internal_stream,
        &raw mut num_parsed_boxes,
        &raw mut internal_features,
    ) as AvifInfoInternalStatus;
    if status as ::core::ffi::c_uint == kFound as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present(features.is_null())
    {
        memcpy(
            features as *mut ::core::ffi::c_void,
            &raw mut internal_features.primary_item_features as *const ::core::ffi::c_void,
            ::core::mem::size_of::<AvifInfoFeatures>() as size_t,
        );
    }
    return AvifInfoInternalConvertStatus(status);
}
