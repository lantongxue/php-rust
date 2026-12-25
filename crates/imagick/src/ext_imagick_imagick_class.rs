// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _MagickWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _BlobInfo {
    _private: [u8; 0],
}
#[repr(C)]
pub struct SemaphoreInfo {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _Ascii85Info {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _DrawingWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelIterator {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn ceil(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_is_callable(
        callable: *mut zval,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_double(arg: *mut zval, d: ::core::ffi::c_double) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn convert_to_boolean(op: *mut zval);
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickSetIteratorIndex(_: *mut MagickWand, _: ssize_t) -> MagickBooleanType;
    fn DestroyMagickWand(_: *mut MagickWand) -> *mut MagickWand;
    fn CloneMagickWand(_: *const MagickWand) -> *mut MagickWand;
    fn NewMagickWand() -> *mut MagickWand;
    fn MagickGetIteratorIndex(_: *mut MagickWand) -> ssize_t;
    fn MagickSetLastIterator(_: *mut MagickWand);
    fn MagickSetFirstIterator(_: *mut MagickWand);
    fn MagickRelinquishMemory(_: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn ClearMagickWand(_: *mut MagickWand);
    fn MagickResetIterator(_: *mut MagickWand);
    fn DestroyExceptionInfo(_: *mut ExceptionInfo) -> *mut ExceptionInfo;
    fn AcquireExceptionInfo() -> *mut ExceptionInfo;
    fn AcquireImageInfo() -> *mut ImageInfo;
    fn DestroyImageInfo(_: *mut ImageInfo) -> *mut ImageInfo;
    fn DestroyKernelInfo(_: *mut KernelInfo) -> *mut KernelInfo;
    fn AcquireKernelInfo(_: *const ::core::ffi::c_char) -> *mut KernelInfo;
    fn DestroyString(_: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn GetNextImageRegistry() -> *mut ::core::ffi::c_char;
    fn SetImageRegistry(
        _: RegistryType,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_void,
        _: *mut ExceptionInfo,
    ) -> MagickBooleanType;
    fn GetImageRegistry(
        _: RegistryType,
        _: *const ::core::ffi::c_char,
        _: *mut ExceptionInfo,
    ) -> *mut ::core::ffi::c_void;
    fn ResetImageRegistryIterator();
    fn AcquireAlignedMemory(_: size_t, _: size_t) -> *mut ::core::ffi::c_void;
    fn RelinquishMagickMemory(_: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn GetMagickFeatures() -> *const ::core::ffi::c_char;
    fn MagickToMime(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn InterpretImageProperties(
        _: *const ImageInfo,
        _: *mut Image,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn DeleteImageProperty(
        _: *mut Image,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn PixelGetOpacity(_: *const PixelWand) -> ::core::ffi::c_double;
    fn PixelGetAlpha(_: *const PixelWand) -> ::core::ffi::c_double;
    fn PixelSetColor(
        _: *mut PixelWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DestroyPixelWand(_: *mut PixelWand) -> *mut PixelWand;
    fn NewPixelWand() -> *mut PixelWand;
    fn PixelSetAlpha(_: *mut PixelWand, _: ::core::ffi::c_double);
    fn PixelSetOpacity(_: *mut PixelWand, _: ::core::ffi::c_double);
    fn NewDrawingWand() -> *mut DrawingWand;
    fn DestroyDrawingWand(_: *mut DrawingWand) -> *mut DrawingWand;
    fn DrawSetFillColor(_: *mut DrawingWand, _: *const PixelWand);
    fn DrawRoundRectangle(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawSetStrokeWidth(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetStrokeColor(_: *mut DrawingWand, _: *const PixelWand);
    fn NewPixelIterator(_: *mut MagickWand) -> *mut PixelIterator;
    fn NewPixelRegionIterator(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: size_t,
        _: size_t,
    ) -> *mut PixelIterator;
    fn MagickGetImageAttribute(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickGetImageIndex(_: *mut MagickWand) -> ssize_t;
    fn MagickPaintFloodfillImage(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: *const PixelWand,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickRemapImage(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: DitherMethod,
    ) -> MagickBooleanType;
    fn MagickPaintOpaqueImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const PixelWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickPaintTransparentImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickRadialBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickRecolorImage(
        _: *mut MagickWand,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageAttribute(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickGetImageExtrema(
        _: *mut MagickWand,
        _: *mut size_t,
        _: *mut size_t,
    ) -> MagickBooleanType;
    fn MagickColorFloodfillImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: *const PixelWand,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickGetImageChannelExtrema(
        _: *mut MagickWand,
        _: ChannelType,
        _: *mut size_t,
        _: *mut size_t,
    ) -> MagickBooleanType;
    fn MagickReduceNoiseImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageMatte(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickMapImage(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickMatteFloodfillImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: *const PixelWand,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickMedianFilterImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickAverageImages(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickFlattenImages(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickMosaicImages(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickGetImageSize(_: *mut MagickWand) -> MagickSizeType;
    fn MagickQueryConfigureOption(
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickGetHomeURL() -> *mut ::core::ffi::c_char;
    fn MagickGetOption(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickGetImageProperty(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickGetImageArtifact(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickGetImageProfiles(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickGetImageProperties(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickQueryConfigureOptions(
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickQueryFonts(
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickQueryFormats(
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickGetFilename(_: *const MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetFormat(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetFont(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetColorspace(_: *mut MagickWand) -> ColorspaceType;
    fn MagickGetCompression(_: *mut MagickWand) -> CompressionType;
    fn MagickGetCopyright() -> *const ::core::ffi::c_char;
    fn MagickGetPackageName() -> *const ::core::ffi::c_char;
    fn MagickGetQuantumDepth(_: *mut size_t) -> *const ::core::ffi::c_char;
    fn MagickGetQuantumRange(_: *mut size_t) -> *const ::core::ffi::c_char;
    fn MagickGetReleaseDate() -> *const ::core::ffi::c_char;
    fn MagickGetVersion(_: *mut size_t) -> *const ::core::ffi::c_char;
    fn MagickQueryMultilineFontMetrics(
        _: *mut MagickWand,
        _: *const DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_double;
    fn MagickQueryFontMetrics(
        _: *mut MagickWand,
        _: *const DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_double;
    fn MagickGetSamplingFactors(
        _: *mut MagickWand,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_double;
    fn MagickGetPointsize(_: *mut MagickWand) -> ::core::ffi::c_double;
    fn MagickGetGravity(_: *mut MagickWand) -> GravityType;
    fn MagickGetInterlaceScheme(_: *mut MagickWand) -> InterlaceType;
    fn MagickSetOption(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetResolution(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetResourceLimit(
        type_0: ResourceType,
        limit: MagickSizeType,
    ) -> MagickBooleanType;
    fn MagickSetSamplingFactors(
        _: *mut MagickWand,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetSize(_: *mut MagickWand, _: size_t, _: size_t) -> MagickBooleanType;
    fn MagickSetSizeOffset(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickSetType(_: *mut MagickWand, _: ImageType) -> MagickBooleanType;
    fn MagickSetPointsize(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickDeleteImageArtifact(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickGetAntialias(_: *const MagickWand) -> MagickBooleanType;
    fn MagickGetPage(
        _: *const MagickWand,
        _: *mut size_t,
        _: *mut size_t,
        _: *mut ssize_t,
        _: *mut ssize_t,
    ) -> MagickBooleanType;
    fn MagickGetSize(
        _: *const MagickWand,
        _: *mut size_t,
        _: *mut size_t,
    ) -> MagickBooleanType;
    fn MagickGetSizeOffset(_: *const MagickWand, _: *mut ssize_t) -> MagickBooleanType;
    fn MagickProfileImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_void,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetAntialias(_: *mut MagickWand, _: MagickBooleanType) -> MagickBooleanType;
    fn MagickSetBackgroundColor(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetColorspace(_: *mut MagickWand, _: ColorspaceType) -> MagickBooleanType;
    fn MagickSetCompression(_: *mut MagickWand, _: CompressionType) -> MagickBooleanType;
    fn MagickSetCompressionQuality(_: *mut MagickWand, _: size_t) -> MagickBooleanType;
    fn MagickSetFilename(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetFormat(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetFont(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetGravity(_: *mut MagickWand, _: GravityType) -> MagickBooleanType;
    fn MagickSetImageArtifact(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetImageProfile(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_void,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetImageProperty(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetInterlaceScheme(
        _: *mut MagickWand,
        _: InterlaceType,
    ) -> MagickBooleanType;
    fn MagickSetPage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickGetResourceLimit(_: ResourceType) -> MagickSizeType;
    fn MagickGetResource(_: ResourceType) -> MagickSizeType;
    fn MagickGetCompressionQuality(_: *mut MagickWand) -> size_t;
    fn MagickRemoveImageProfile(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn MagickGetImageProfile(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn MagickGetImageChannelStatistics(_: *mut MagickWand) -> *mut ChannelStatistics;
    fn MagickGetImageFormat(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetImageFilename(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetImageSignature(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickIdentifyImage(_: *mut MagickWand) -> *mut ::core::ffi::c_char;
    fn MagickGetImageColorspace(_: *mut MagickWand) -> ColorspaceType;
    fn MagickGetImageCompose(_: *mut MagickWand) -> CompositeOperator;
    fn MagickGetImageCompression(_: *mut MagickWand) -> CompressionType;
    fn MagickGetImageDispose(_: *mut MagickWand) -> DisposeType;
    fn MagickGetImageGamma(_: *mut MagickWand) -> ::core::ffi::c_double;
    fn MagickGetImageTotalInkDensity(_: *mut MagickWand) -> ::core::ffi::c_double;
    fn MagickGetImageGravity(_: *mut MagickWand) -> GravityType;
    fn GetImageFromMagickWand(_: *const MagickWand) -> *mut Image;
    fn MagickGetImageType(_: *mut MagickWand) -> ImageType;
    fn MagickGetImageInterlaceScheme(_: *mut MagickWand) -> InterlaceType;
    fn MagickGetImageInterpolateMethod(_: *mut MagickWand) -> InterpolatePixelMethod;
    fn MagickResizeImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: FilterTypes,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickBrightnessContrastImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickCharcoalImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickChopImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickClampImageChannel(_: *mut MagickWand, _: ChannelType) -> MagickBooleanType;
    fn MagickClipImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickClipImagePath(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickClutImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const MagickWand,
    ) -> MagickBooleanType;
    fn MagickColorDecisionListImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickColorizeImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickColorMatrixImage(
        _: *mut MagickWand,
        _: *const KernelInfo,
    ) -> MagickBooleanType;
    fn MagickCommentImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickCompositeImage(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: CompositeOperator,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickCompositeImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const MagickWand,
        _: CompositeOperator,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickCompositeImageGravity(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: CompositeOperator,
        _: GravityType,
    ) -> MagickBooleanType;
    fn MagickContrastImage(
        _: *mut MagickWand,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickContrastStretchImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickConvolveImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickCropImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickCycleColormapImage(_: *mut MagickWand, _: ssize_t) -> MagickBooleanType;
    fn MagickDecipherImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickDeskewImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickDespeckleImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickDisplayImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickDisplayImages(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickDistortImage(
        _: *mut MagickWand,
        _: DistortImageMethod,
        _: size_t,
        _: *const ::core::ffi::c_double,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickDrawImage(_: *mut MagickWand, _: *const DrawingWand) -> MagickBooleanType;
    fn MagickEdgeImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickEmbossImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickEncipherImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickEnhanceImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickEqualizeImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickEvaluateImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: MagickEvaluateOperator,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickExportImagePixels(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: size_t,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: StorageType,
        _: *mut ::core::ffi::c_void,
    ) -> MagickBooleanType;
    fn MagickExtentImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickFilterImage(_: *mut MagickWand, _: *const KernelInfo) -> MagickBooleanType;
    fn MagickFilterImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const KernelInfo,
    ) -> MagickBooleanType;
    fn MagickFlipImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickFloodfillPaintImage(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: *const PixelWand,
        _: ssize_t,
        _: ssize_t,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickFlopImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickForwardFourierTransformImage(
        _: *mut MagickWand,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickFrameImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickFunctionImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: MagickFunction,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGammaImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGaussianBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageAlphaChannel(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickGetImageBackgroundColor(
        _: *mut MagickWand,
        _: *mut PixelWand,
    ) -> MagickBooleanType;
    fn MagickGetImageBluePrimary(
        _: *mut MagickWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageBorderColor(
        _: *mut MagickWand,
        _: *mut PixelWand,
    ) -> MagickBooleanType;
    fn MagickGetImageChannelDistortion(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: ChannelType,
        _: MetricType,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageChannelKurtosis(
        _: *mut MagickWand,
        _: ChannelType,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageChannelMean(
        _: *mut MagickWand,
        _: ChannelType,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageChannelRange(
        _: *mut MagickWand,
        _: ChannelType,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageColormapColor(
        _: *mut MagickWand,
        _: size_t,
        _: *mut PixelWand,
    ) -> MagickBooleanType;
    fn MagickGetImageDistortion(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: MetricType,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageGreenPrimary(
        _: *mut MagickWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageMatteColor(
        _: *mut MagickWand,
        _: *mut PixelWand,
    ) -> MagickBooleanType;
    fn MagickGetImageLength(
        _: *mut MagickWand,
        _: *mut MagickSizeType,
    ) -> MagickBooleanType;
    fn MagickGetImagePage(
        _: *mut MagickWand,
        _: *mut size_t,
        _: *mut size_t,
        _: *mut ssize_t,
        _: *mut ssize_t,
    ) -> MagickBooleanType;
    fn MagickGetImagePixelColor(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: *mut PixelWand,
    ) -> MagickBooleanType;
    fn MagickGetImageRedPrimary(
        _: *mut MagickWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageResolution(
        _: *mut MagickWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickGetImageWhitePoint(
        _: *mut MagickWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickHaldClutImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const MagickWand,
    ) -> MagickBooleanType;
    fn MagickHasNextImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickHasPreviousImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickImplodeImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickImportImagePixels(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: size_t,
        _: size_t,
        _: *const ::core::ffi::c_char,
        _: StorageType,
        _: *const ::core::ffi::c_void,
    ) -> MagickBooleanType;
    fn MagickInverseFourierTransformImage(
        _: *mut MagickWand,
        _: *mut MagickWand,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickLabelImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickLevelImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickLinearStretchImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickLiquidRescaleImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickLocalContrastImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickMagnifyImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickMinifyImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickModulateImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickMorphologyImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: MorphologyMethod,
        _: ssize_t,
        _: *const KernelInfo,
    ) -> MagickBooleanType;
    fn MagickMotionBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickNegateImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickNewImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickNextImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickNormalizeImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
    ) -> MagickBooleanType;
    fn MagickOilPaintImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickOpaquePaintImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const PixelWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickOrderedPosterizeImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickOptimizeImageTransparency(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickTransparentPaintImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        invert: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickPingImageBlob(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_void,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickPolaroidImage(
        _: *mut MagickWand,
        _: *const DrawingWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickPosterizeImage(
        _: *mut MagickWand,
        _: size_t,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickPreviousImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickQuantizeImage(
        _: *mut MagickWand,
        _: size_t,
        _: ColorspaceType,
        _: size_t,
        _: MagickBooleanType,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickQuantizeImages(
        _: *mut MagickWand,
        _: size_t,
        _: ColorspaceType,
        _: size_t,
        _: MagickBooleanType,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickRaiseImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickRandomThresholdImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickReadImageBlob(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_void,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickRemoveImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickResampleImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: FilterTypes,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickResetImagePage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickRollImage(_: *mut MagickWand, _: ssize_t, _: ssize_t) -> MagickBooleanType;
    fn MagickRotateImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickRotationalBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSampleImage(_: *mut MagickWand, _: size_t, _: size_t) -> MagickBooleanType;
    fn MagickScaleImage(_: *mut MagickWand, _: size_t, _: size_t) -> MagickBooleanType;
    fn MagickSegmentImage(
        _: *mut MagickWand,
        _: ColorspaceType,
        _: MagickBooleanType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSelectiveBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSeparateImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
    ) -> MagickBooleanType;
    fn MagickSepiaToneImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImage(_: *mut MagickWand, _: *const MagickWand) -> MagickBooleanType;
    fn MagickSetImageAlphaChannel(
        _: *mut MagickWand,
        _: AlphaChannelType,
    ) -> MagickBooleanType;
    fn MagickSetImageBackgroundColor(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetImageBias(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageBluePrimary(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageBorderColor(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetImageChannelDepth(
        _: *mut MagickWand,
        _: ChannelType,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetImageClipMask(
        _: *mut MagickWand,
        _: *const MagickWand,
    ) -> MagickBooleanType;
    fn MagickSetImageColormapColor(
        _: *mut MagickWand,
        _: size_t,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetImageColorspace(
        _: *mut MagickWand,
        _: ColorspaceType,
    ) -> MagickBooleanType;
    fn MagickSetImageCompose(
        _: *mut MagickWand,
        _: CompositeOperator,
    ) -> MagickBooleanType;
    fn MagickBorderImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: size_t,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetImageDelay(_: *mut MagickWand, _: size_t) -> MagickBooleanType;
    fn MagickSetImageDepth(_: *mut MagickWand, _: size_t) -> MagickBooleanType;
    fn MagickSetImageDispose(_: *mut MagickWand, _: DisposeType) -> MagickBooleanType;
    fn MagickSetImageCompressionQuality(
        _: *mut MagickWand,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetImageExtent(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickSetImageFilename(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetImageFormat(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickSetImageGamma(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageGravity(_: *mut MagickWand, _: GravityType) -> MagickBooleanType;
    fn MagickSetImageGreenPrimary(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageInterlaceScheme(
        _: *mut MagickWand,
        _: InterlaceType,
    ) -> MagickBooleanType;
    fn MagickSetImageInterpolateMethod(
        _: *mut MagickWand,
        _: InterpolatePixelMethod,
    ) -> MagickBooleanType;
    fn MagickSetImageIterations(_: *mut MagickWand, _: size_t) -> MagickBooleanType;
    fn MagickSetImageMatte(
        _: *mut MagickWand,
        _: MagickBooleanType,
    ) -> MagickBooleanType;
    fn MagickSetImageMatteColor(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetImageOpacity(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageOrientation(
        _: *mut MagickWand,
        _: OrientationType,
    ) -> MagickBooleanType;
    fn MagickSetImagePage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickSetImageRedPrimary(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageRenderingIntent(
        _: *mut MagickWand,
        _: RenderingIntent,
    ) -> MagickBooleanType;
    fn MagickSetImageResolution(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSetImageScene(_: *mut MagickWand, _: size_t) -> MagickBooleanType;
    fn MagickSetImageTicksPerSecond(_: *mut MagickWand, _: ssize_t) -> MagickBooleanType;
    fn MagickSetImageType(_: *mut MagickWand, _: ImageType) -> MagickBooleanType;
    fn MagickSetImageUnits(_: *mut MagickWand, _: ResolutionType) -> MagickBooleanType;
    fn MagickSetImageWhitePoint(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickShadeImage(
        _: *mut MagickWand,
        _: MagickBooleanType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickShadowImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickSharpenImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickShaveImage(_: *mut MagickWand, _: size_t, _: size_t) -> MagickBooleanType;
    fn MagickShearImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSigmoidalContrastImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: MagickBooleanType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSketchImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSolarizeImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSparseColorImage(
        _: *mut MagickWand,
        _: ChannelType,
        _: SparseColorMethod,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickSpliceImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickSpreadImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickStatisticImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: StatisticType,
        _: size_t,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickStripImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickSwirlImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickTintImage(
        _: *mut MagickWand,
        _: *const PixelWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickTransformImageColorspace(
        _: *mut MagickWand,
        _: ColorspaceType,
    ) -> MagickBooleanType;
    fn MagickTransposeImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickTransverseImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickThresholdImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickThumbnailImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickTrimImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickUniqueImageColors(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickUnsharpMaskImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickVignetteImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ssize_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickWaveImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickWhiteThresholdImage(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickAdaptiveBlurImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickAdaptiveResizeImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
    ) -> MagickBooleanType;
    fn MagickAdaptiveSharpenImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickAdaptiveThresholdImage(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
    ) -> MagickBooleanType;
    fn MagickAddImage(_: *mut MagickWand, _: *const MagickWand) -> MagickBooleanType;
    fn MagickAddNoiseImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: NoiseType,
    ) -> MagickBooleanType;
    fn MagickAffineTransformImage(
        _: *mut MagickWand,
        _: *const DrawingWand,
    ) -> MagickBooleanType;
    fn MagickAnnotateImage(
        _: *mut MagickWand,
        _: *const DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickAnimateImages(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn MagickAutoGammaImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
    ) -> MagickBooleanType;
    fn MagickBlueShiftImage(
        _: *mut MagickWand,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn MagickAutoLevelImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
    ) -> MagickBooleanType;
    fn MagickAutoOrientImage(_: *mut MagickWand) -> MagickBooleanType;
    fn MagickBlackThresholdImage(
        _: *mut MagickWand,
        _: *const PixelWand,
    ) -> MagickBooleanType;
    fn MagickSetImageCompression(
        _: *mut MagickWand,
        _: CompressionType,
    ) -> MagickBooleanType;
    fn MagickSetImageProgressMonitor(
        _: *mut MagickWand,
        _: MagickProgressMonitor,
        _: *mut ::core::ffi::c_void,
    ) -> MagickProgressMonitor;
    fn MagickMontageImage(
        _: *mut MagickWand,
        _: *const DrawingWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        _: MontageMode,
        _: *const ::core::ffi::c_char,
    ) -> *mut MagickWand;
    fn MagickOptimizeImageLayers(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickPreviewImages(wand: *mut MagickWand, _: PreviewType) -> *mut MagickWand;
    fn MagickSimilarityImage(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: *mut RectangleInfo,
        _: *mut ::core::ffi::c_double,
    ) -> *mut MagickWand;
    fn MagickSmushImages(
        _: *mut MagickWand,
        _: MagickBooleanType,
        _: ssize_t,
    ) -> *mut MagickWand;
    fn MagickSteganoImage(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: ssize_t,
    ) -> *mut MagickWand;
    fn MagickStereoImage(_: *mut MagickWand, _: *const MagickWand) -> *mut MagickWand;
    fn MagickTextureImage(_: *mut MagickWand, _: *const MagickWand) -> *mut MagickWand;
    fn MagickTransformImage(
        _: *mut MagickWand,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> *mut MagickWand;
    fn MagickAppendImages(_: *mut MagickWand, _: MagickBooleanType) -> *mut MagickWand;
    fn MagickCoalesceImages(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickCombineImages(_: *mut MagickWand, _: ChannelType) -> *mut MagickWand;
    fn MagickCompareImageChannels(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: ChannelType,
        _: MetricType,
        _: *mut ::core::ffi::c_double,
    ) -> *mut MagickWand;
    fn MagickCompareImages(
        _: *mut MagickWand,
        _: *const MagickWand,
        _: MetricType,
        _: *mut ::core::ffi::c_double,
    ) -> *mut MagickWand;
    fn MagickCompareImageLayers(
        _: *mut MagickWand,
        _: ImageLayerMethod,
    ) -> *mut MagickWand;
    fn MagickDeconstructImages(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickEvaluateImages(
        _: *mut MagickWand,
        _: MagickEvaluateOperator,
    ) -> *mut MagickWand;
    fn MagickFxImageChannel(
        _: *mut MagickWand,
        _: ChannelType,
        _: *const ::core::ffi::c_char,
    ) -> *mut MagickWand;
    fn MagickGetImage(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickGetImageClipMask(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickGetImageRegion(
        _: *mut MagickWand,
        _: size_t,
        _: size_t,
        _: ssize_t,
        _: ssize_t,
    ) -> *mut MagickWand;
    fn MagickMergeImageLayers(
        _: *mut MagickWand,
        _: ImageLayerMethod,
    ) -> *mut MagickWand;
    fn MagickMorphImages(_: *mut MagickWand, _: size_t) -> *mut MagickWand;
    fn MagickGetImageOrientation(_: *mut MagickWand) -> OrientationType;
    fn MagickGetImageHistogram(
        _: *mut MagickWand,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn MagickGetImageRenderingIntent(_: *mut MagickWand) -> RenderingIntent;
    fn MagickGetImageUnits(_: *mut MagickWand) -> ResolutionType;
    fn MagickGetImageIterations(_: *mut MagickWand) -> size_t;
    fn MagickGetImageDepth(_: *mut MagickWand) -> size_t;
    fn MagickGetImageHeight(_: *mut MagickWand) -> size_t;
    fn MagickGetImageColors(_: *mut MagickWand) -> size_t;
    fn MagickGetImageScene(_: *mut MagickWand) -> size_t;
    fn MagickGetImageTicksPerSecond(_: *mut MagickWand) -> size_t;
    fn MagickGetImageWidth(_: *mut MagickWand) -> size_t;
    fn MagickGetImageCompressionQuality(_: *mut MagickWand) -> size_t;
    fn MagickGetImageDelay(_: *mut MagickWand) -> size_t;
    fn MagickGetNumberImages(_: *mut MagickWand) -> size_t;
    fn MagickGetImageChannelDepth(_: *mut MagickWand, _: ChannelType) -> size_t;
    fn MagickGetImageBlob(
        _: *mut MagickWand,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn MagickGetImagesBlob(
        _: *mut MagickWand,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn MagickSetImageVirtualPixelMethod(
        _: *mut MagickWand,
        _: VirtualPixelMethod,
    ) -> VirtualPixelMethod;
    fn MagickGetImageVirtualPixelMethod(_: *mut MagickWand) -> VirtualPixelMethod;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn php_trim(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
        mode: ::core::ffi::c_int,
    ) -> *mut zend_string;
    static mut imagick_globals: zend_imagick_globals;
    static mut php_imagick_sc_entry: *mut zend_class_entry;
    static mut php_imagick_exception_class_entry: *mut zend_class_entry;
    static mut php_imagickdraw_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixel_sc_entry: *mut zend_class_entry;
    static mut php_imagickkernel_sc_entry: *mut zend_class_entry;
    static mut php_imagickkernel_exception_class_entry: *mut zend_class_entry;
    fn php_imagick_check_font(
        font: *mut ::core::ffi::c_char,
        font_len: ::core::ffi::c_int,
    ) -> zend_bool;
    fn php_imagick_thumbnail_dimensions(
        magick_wand: *mut MagickWand,
        bestfit: zend_bool,
        desired_width: zend_long,
        desired_height: zend_long,
        new_width: *mut zend_long,
        new_height: *mut zend_long,
        legacy: zend_bool,
    ) -> zend_bool;
    fn php_imagick_zval_to_double_array(
        param_array: *mut zval,
        num_elements: *mut zend_long,
    ) -> *mut ::core::ffi::c_double;
    fn php_imagick_zval_to_long_array(
        param_array: *mut zval,
        num_elements: *mut zend_long,
    ) -> *mut zend_long;
    fn php_imagick_zval_to_char_array(
        param_array: *mut zval,
        num_elements: *mut zend_long,
    ) -> *mut ::core::ffi::c_uchar;
    fn php_imagick_progress_monitor(
        text: *const ::core::ffi::c_char,
        offset: MagickOffsetType,
        span: MagickSizeType,
        client_data: *mut ::core::ffi::c_void,
    ) -> MagickBooleanType;
    fn php_imagick_progress_monitor_callable(
        text: *const ::core::ffi::c_char,
        offset: MagickOffsetType,
        span: MagickSizeType,
        client_data: *mut ::core::ffi::c_void,
    ) -> MagickBooleanType;
    fn php_imagick_validate_map(map: *const ::core::ffi::c_char) -> zend_bool;
    fn php_imagick_file_access_check(
        filename: *const ::core::ffi::c_char,
    ) -> php_imagick_rw_result_t;
    fn php_imagick_zval_to_pixelwand(
        param: *mut zval,
        caller: php_imagick_class_type_t,
        allocated: *mut zend_bool,
    ) -> *mut PixelWand;
    fn php_imagick_zval_to_opacity(
        param: *mut zval,
        caller: php_imagick_class_type_t,
        allocated: *mut zend_bool,
    ) -> *mut PixelWand;
    fn php_imagick_set_locale() -> *mut ::core::ffi::c_char;
    fn php_imagick_restore_locale(old_locale: *const ::core::ffi::c_char);
    fn php_imagick_clone_pixelwand(source: *mut PixelWand) -> *mut PixelWand;
    fn php_imagick_replace_magickwand(
        obj: *mut php_imagick_object,
        new_wand: *mut MagickWand,
    );
    fn php_imagick_replace_pixelwand(
        obj: *mut php_imagickpixel_object,
        new_wand: *mut PixelWand,
    );
    fn php_imagick_ensure_not_empty(magick_wand: *mut MagickWand) -> zend_bool;
    fn php_imagick_pixel_iterator_new(
        pixel_it: *mut PixelIterator,
        return_value: *mut zval,
    );
    fn php_imagick_convert_imagick_exception(
        magick_wand: *mut MagickWand,
        default_message: *const ::core::ffi::c_char,
    );
    fn php_imagick_rw_fail_to_exception(
        magick_wand: *mut MagickWand,
        rc: php_imagick_rw_result_t,
        filename: *const ::core::ffi::c_char,
    );
    fn php_imagick_throw_exception(
        type_0: php_imagick_class_type_t,
        description: *const ::core::ffi::c_char,
    );
    fn php_imagick_file_init(
        file: *mut php_imagick_file_t,
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
    ) -> zend_bool;
    fn php_imagick_file_deinit(file: *mut php_imagick_file_t);
    fn php_imagick_read_file(
        intern: *mut php_imagick_object,
        file: *mut php_imagick_file_t,
        type_0: ImagickOperationType,
    ) -> php_imagick_rw_result_t;
    fn php_imagick_write_file(
        intern: *mut php_imagick_object,
        file: *mut php_imagick_file_t,
        type_0: ImagickOperationType,
        adjoin: zend_bool,
    ) -> php_imagick_rw_result_t;
    fn php_imagick_stream_handler(
        intern: *mut php_imagick_object,
        stream: *mut php_stream,
        type_0: ImagickOperationType,
    ) -> zend_bool;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
// Hand-written bitfield accessors (round 553, after round 525): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
pub type zend_bool = bool;
pub type MagickWand = _MagickWand;
pub type Quantum = ::core::ffi::c_ushort;
pub type MagickOffsetType = ::core::ffi::c_longlong;
pub type MagickSizeType = ::core::ffi::c_ulonglong;
pub type ChannelType = ::core::ffi::c_uint;
pub const DefaultChannels: ChannelType = 134217719;
pub const SyncChannels: ChannelType = 256;
pub const GrayChannels: ChannelType = 128;
pub const RGBChannels: ChannelType = 128;
pub const TrueAlphaChannel: ChannelType = 64;
pub const AllChannels: ChannelType = 134217727;
pub const CompositeChannels: ChannelType = 47;
pub const IndexChannel: ChannelType = 32;
pub const BlackChannel: ChannelType = 32;
pub const MatteChannel: ChannelType = 8;
pub const OpacityChannel: ChannelType = 8;
pub const AlphaChannel: ChannelType = 8;
pub const YellowChannel: ChannelType = 4;
pub const BlueChannel: ChannelType = 4;
pub const MagentaChannel: ChannelType = 2;
pub const GreenChannel: ChannelType = 2;
pub const CyanChannel: ChannelType = 1;
pub const GrayChannel: ChannelType = 1;
pub const RedChannel: ChannelType = 1;
pub const UndefinedChannel: ChannelType = 0;
pub type ClassType = ::core::ffi::c_uint;
pub const PseudoClass: ClassType = 2;
pub const DirectClass: ClassType = 1;
pub const UndefinedClass: ClassType = 0;
pub type MagickBooleanType = ::core::ffi::c_uint;
pub const MagickTrue: MagickBooleanType = 1;
pub const MagickFalse: MagickBooleanType = 0;
pub type BlobInfo = _BlobInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ExceptionInfo {
    pub severity: ExceptionType,
    pub error_number: ::core::ffi::c_int,
    pub reason: *mut ::core::ffi::c_char,
    pub description: *mut ::core::ffi::c_char,
    pub exceptions: *mut ::core::ffi::c_void,
    pub relinquish: MagickBooleanType,
    pub semaphore: *mut SemaphoreInfo,
    pub signature: size_t,
}
pub type ExceptionType = ::core::ffi::c_uint;
pub const PolicyFatalError: ExceptionType = 799;
pub const ConfigureFatalError: ExceptionType = 795;
pub const RegistryFatalError: ExceptionType = 790;
pub const MonitorFatalError: ExceptionType = 785;
pub const XServerFatalError: ExceptionType = 780;
pub const RandomFatalError: ExceptionType = 775;
pub const WandFatalError: ExceptionType = 770;
pub const ImageFatalError: ExceptionType = 765;
pub const DrawFatalError: ExceptionType = 760;
pub const ModuleFatalError: ExceptionType = 755;
pub const FilterFatalError: ExceptionType = 752;
pub const CoderFatalError: ExceptionType = 750;
pub const CacheFatalError: ExceptionType = 745;
pub const StreamFatalError: ExceptionType = 740;
pub const BlobFatalError: ExceptionType = 735;
pub const FileOpenFatalError: ExceptionType = 730;
pub const CorruptImageFatalError: ExceptionType = 725;
pub const MissingDelegateFatalError: ExceptionType = 720;
pub const DelegateFatalError: ExceptionType = 715;
pub const OptionFatalError: ExceptionType = 710;
pub const TypeFatalError: ExceptionType = 705;
pub const ResourceLimitFatalError: ExceptionType = 700;
pub const FatalErrorException: ExceptionType = 700;
pub const PolicyError: ExceptionType = 499;
pub const ConfigureError: ExceptionType = 495;
pub const RegistryError: ExceptionType = 490;
pub const MonitorError: ExceptionType = 485;
pub const XServerError: ExceptionType = 480;
pub const RandomError: ExceptionType = 475;
pub const WandError: ExceptionType = 470;
pub const ImageError: ExceptionType = 465;
pub const DrawError: ExceptionType = 460;
pub const ModuleError: ExceptionType = 455;
pub const FilterError: ExceptionType = 452;
pub const CoderError: ExceptionType = 450;
pub const CacheError: ExceptionType = 445;
pub const StreamError: ExceptionType = 440;
pub const BlobError: ExceptionType = 435;
pub const FileOpenError: ExceptionType = 430;
pub const CorruptImageError: ExceptionType = 425;
pub const MissingDelegateError: ExceptionType = 420;
pub const DelegateError: ExceptionType = 415;
pub const OptionError: ExceptionType = 410;
pub const TypeError: ExceptionType = 405;
pub const ResourceLimitError: ExceptionType = 400;
pub const ErrorException: ExceptionType = 400;
pub const PolicyWarning: ExceptionType = 399;
pub const ConfigureWarning: ExceptionType = 395;
pub const RegistryWarning: ExceptionType = 390;
pub const MonitorWarning: ExceptionType = 385;
pub const XServerWarning: ExceptionType = 380;
pub const RandomWarning: ExceptionType = 375;
pub const WandWarning: ExceptionType = 370;
pub const ImageWarning: ExceptionType = 365;
pub const DrawWarning: ExceptionType = 360;
pub const ModuleWarning: ExceptionType = 355;
pub const FilterWarning: ExceptionType = 352;
pub const CoderWarning: ExceptionType = 350;
pub const CacheWarning: ExceptionType = 345;
pub const StreamWarning: ExceptionType = 340;
pub const BlobWarning: ExceptionType = 335;
pub const FileOpenWarning: ExceptionType = 330;
pub const CorruptImageWarning: ExceptionType = 325;
pub const MissingDelegateWarning: ExceptionType = 320;
pub const DelegateWarning: ExceptionType = 315;
pub const OptionWarning: ExceptionType = 310;
pub const TypeWarning: ExceptionType = 305;
pub const ResourceLimitWarning: ExceptionType = 300;
pub const WarningException: ExceptionType = 300;
pub const UndefinedException: ExceptionType = 0;
pub type ExceptionInfo = _ExceptionInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Image {
    pub storage_class: ClassType,
    pub colorspace: ColorspaceType,
    pub compression: CompressionType,
    pub quality: size_t,
    pub orientation: OrientationType,
    pub taint: MagickBooleanType,
    pub matte: MagickBooleanType,
    pub columns: size_t,
    pub rows: size_t,
    pub depth: size_t,
    pub colors: size_t,
    pub colormap: *mut PixelPacket,
    pub background_color: PixelPacket,
    pub border_color: PixelPacket,
    pub matte_color: PixelPacket,
    pub gamma: ::core::ffi::c_double,
    pub chromaticity: ChromaticityInfo,
    pub rendering_intent: RenderingIntent,
    pub profiles: *mut ::core::ffi::c_void,
    pub units: ResolutionType,
    pub montage: *mut ::core::ffi::c_char,
    pub directory: *mut ::core::ffi::c_char,
    pub geometry: *mut ::core::ffi::c_char,
    pub offset: ssize_t,
    pub x_resolution: ::core::ffi::c_double,
    pub y_resolution: ::core::ffi::c_double,
    pub page: RectangleInfo,
    pub extract_info: RectangleInfo,
    pub tile_info: RectangleInfo,
    pub bias: ::core::ffi::c_double,
    pub blur: ::core::ffi::c_double,
    pub fuzz: ::core::ffi::c_double,
    pub filter: FilterTypes,
    pub interlace: InterlaceType,
    pub endian: EndianType,
    pub gravity: GravityType,
    pub compose: CompositeOperator,
    pub dispose: DisposeType,
    pub clip_mask: *mut _Image,
    pub scene: size_t,
    pub delay: size_t,
    pub ticks_per_second: ssize_t,
    pub iterations: size_t,
    pub total_colors: size_t,
    pub start_loop: ssize_t,
    pub error: ErrorInfo,
    pub timer: TimerInfo,
    pub progress_monitor: MagickProgressMonitor,
    pub client_data: *mut ::core::ffi::c_void,
    pub cache: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub ascii85: *mut Ascii85Info,
    pub blob: *mut BlobInfo,
    pub filename: [::core::ffi::c_char; 4096],
    pub magick_filename: [::core::ffi::c_char; 4096],
    pub magick: [::core::ffi::c_char; 4096],
    pub magick_columns: size_t,
    pub magick_rows: size_t,
    pub exception: ExceptionInfo,
    pub debug: MagickBooleanType,
    pub reference_count: ssize_t,
    pub semaphore: *mut SemaphoreInfo,
    pub color_profile: ProfileInfo,
    pub iptc_profile: ProfileInfo,
    pub generic_profile: *mut ProfileInfo,
    pub generic_profiles: size_t,
    pub signature: size_t,
    pub previous: *mut _Image,
    pub list: *mut _Image,
    pub next: *mut _Image,
    pub interpolate: InterpolatePixelMethod,
    pub black_point_compensation: MagickBooleanType,
    pub transparent_color: PixelPacket,
    pub mask: *mut _Image,
    pub tile_offset: RectangleInfo,
    pub properties: *mut ::core::ffi::c_void,
    pub artifacts: *mut ::core::ffi::c_void,
    pub type_0: ImageType,
    pub dither: MagickBooleanType,
    pub extent: MagickSizeType,
    pub ping: MagickBooleanType,
    pub channels: size_t,
    pub timestamp: time_t,
    pub intensity: PixelIntensityMethod,
    pub duration: size_t,
    pub tietz_offset: ::core::ffi::c_long,
}
pub type PixelIntensityMethod = ::core::ffi::c_uint;
pub const MSPixelIntensityMethod: PixelIntensityMethod = 9;
pub const RMSPixelIntensityMethod: PixelIntensityMethod = 8;
pub const Rec709LuminancePixelIntensityMethod: PixelIntensityMethod = 7;
pub const Rec709LumaPixelIntensityMethod: PixelIntensityMethod = 6;
pub const Rec601LuminancePixelIntensityMethod: PixelIntensityMethod = 5;
pub const Rec601LumaPixelIntensityMethod: PixelIntensityMethod = 4;
pub const LightnessPixelIntensityMethod: PixelIntensityMethod = 3;
pub const BrightnessPixelIntensityMethod: PixelIntensityMethod = 2;
pub const AveragePixelIntensityMethod: PixelIntensityMethod = 1;
pub const UndefinedPixelIntensityMethod: PixelIntensityMethod = 0;
pub type ImageType = ::core::ffi::c_uint;
pub const PaletteBilevelMatteType: ImageType = 11;
pub const OptimizeType: ImageType = 10;
pub const ColorSeparationMatteType: ImageType = 9;
pub const ColorSeparationType: ImageType = 8;
pub const TrueColorMatteType: ImageType = 7;
pub const TrueColorType: ImageType = 6;
pub const PaletteMatteType: ImageType = 5;
pub const PaletteType: ImageType = 4;
pub const GrayscaleMatteType: ImageType = 3;
pub const GrayscaleType: ImageType = 2;
pub const BilevelType: ImageType = 1;
pub const UndefinedType: ImageType = 0;
pub type RectangleInfo = _RectangleInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _RectangleInfo {
    pub width: size_t,
    pub height: size_t,
    pub x: ssize_t,
    pub y: ssize_t,
}
pub type PixelPacket = _PixelPacket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _PixelPacket {
    pub blue: Quantum,
    pub green: Quantum,
    pub red: Quantum,
    pub opacity: Quantum,
}
pub type InterpolatePixelMethod = ::core::ffi::c_uint;
pub const CatromInterpolatePixel: InterpolatePixelMethod = 13;
pub const BackgroundInterpolatePixel: InterpolatePixelMethod = 12;
pub const BlendInterpolatePixel: InterpolatePixelMethod = 11;
pub const Average16InterpolatePixel: InterpolatePixelMethod = 10;
pub const Average9InterpolatePixel: InterpolatePixelMethod = 9;
pub const SplineInterpolatePixel: InterpolatePixelMethod = 8;
pub const NearestNeighborInterpolatePixel: InterpolatePixelMethod = 7;
pub const MeshInterpolatePixel: InterpolatePixelMethod = 6;
pub const IntegerInterpolatePixel: InterpolatePixelMethod = 5;
pub const FilterInterpolatePixel: InterpolatePixelMethod = 4;
pub const BilinearInterpolatePixel: InterpolatePixelMethod = 3;
pub const BicubicInterpolatePixel: InterpolatePixelMethod = 2;
pub const AverageInterpolatePixel: InterpolatePixelMethod = 1;
pub const UndefinedInterpolatePixel: InterpolatePixelMethod = 0;
pub type ProfileInfo = _ProfileInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ProfileInfo {
    pub name: *mut ::core::ffi::c_char,
    pub length: size_t,
    pub info: *mut ::core::ffi::c_uchar,
    pub signature: size_t,
}
pub type Ascii85Info = _Ascii85Info;
pub type MagickProgressMonitor = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        MagickOffsetType,
        MagickSizeType,
        *mut ::core::ffi::c_void,
    ) -> MagickBooleanType,
>;
pub type TimerInfo = _TimerInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _TimerInfo {
    pub user: Timer,
    pub elapsed: Timer,
    pub state: TimerState,
    pub signature: size_t,
}
pub type TimerState = ::core::ffi::c_uint;
pub const RunningTimerState: TimerState = 2;
pub const StoppedTimerState: TimerState = 1;
pub const UndefinedTimerState: TimerState = 0;
pub type Timer = _Timer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Timer {
    pub start: ::core::ffi::c_double,
    pub stop: ::core::ffi::c_double,
    pub total: ::core::ffi::c_double,
}
pub type ErrorInfo = _ErrorInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ErrorInfo {
    pub mean_error_per_pixel: ::core::ffi::c_double,
    pub normalized_mean_error: ::core::ffi::c_double,
    pub normalized_maximum_error: ::core::ffi::c_double,
}
pub type DisposeType = ::core::ffi::c_uint;
pub const PreviousDispose: DisposeType = 3;
pub const BackgroundDispose: DisposeType = 2;
pub const NoneDispose: DisposeType = 1;
pub const UndefinedDispose: DisposeType = 0;
pub const UnrecognizedDispose: DisposeType = 0;
pub type CompositeOperator = ::core::ffi::c_uint;
pub const StereoCompositeOp: CompositeOperator = 69;
pub const HardMixCompositeOp: CompositeOperator = 68;
pub const LightenIntensityCompositeOp: CompositeOperator = 67;
pub const DarkenIntensityCompositeOp: CompositeOperator = 66;
pub const MinusSrcCompositeOp: CompositeOperator = 65;
pub const DivideSrcCompositeOp: CompositeOperator = 64;
pub const MathematicsCompositeOp: CompositeOperator = 63;
pub const LinearBurnCompositeOp: CompositeOperator = 62;
pub const LinearDodgeCompositeOp: CompositeOperator = 61;
pub const PinLightCompositeOp: CompositeOperator = 60;
pub const VividLightCompositeOp: CompositeOperator = 59;
pub const PegtopLightCompositeOp: CompositeOperator = 58;
pub const BlurCompositeOp: CompositeOperator = 57;
pub const DistortCompositeOp: CompositeOperator = 56;
pub const DivideDstCompositeOp: CompositeOperator = 55;
pub const XorCompositeOp: CompositeOperator = 54;
pub const ThresholdCompositeOp: CompositeOperator = 53;
pub const ModulusSubtractCompositeOp: CompositeOperator = 52;
pub const SrcOverCompositeOp: CompositeOperator = 51;
pub const SrcOutCompositeOp: CompositeOperator = 50;
pub const SrcInCompositeOp: CompositeOperator = 49;
pub const SrcCompositeOp: CompositeOperator = 48;
pub const SrcAtopCompositeOp: CompositeOperator = 47;
pub const SoftLightCompositeOp: CompositeOperator = 46;
pub const ScreenCompositeOp: CompositeOperator = 45;
pub const SaturateCompositeOp: CompositeOperator = 44;
pub const ReplaceCompositeOp: CompositeOperator = 43;
pub const PlusCompositeOp: CompositeOperator = 42;
pub const OverlayCompositeOp: CompositeOperator = 41;
pub const OverCompositeOp: CompositeOperator = 40;
pub const OutCompositeOp: CompositeOperator = 39;
pub const MultiplyCompositeOp: CompositeOperator = 38;
pub const ModulateCompositeOp: CompositeOperator = 37;
pub const MinusDstCompositeOp: CompositeOperator = 36;
pub const LuminizeCompositeOp: CompositeOperator = 35;
pub const LinearLightCompositeOp: CompositeOperator = 34;
pub const LightenCompositeOp: CompositeOperator = 33;
pub const InCompositeOp: CompositeOperator = 32;
pub const HueCompositeOp: CompositeOperator = 31;
pub const HardLightCompositeOp: CompositeOperator = 30;
pub const ExclusionCompositeOp: CompositeOperator = 29;
pub const DissolveCompositeOp: CompositeOperator = 28;
pub const DisplaceCompositeOp: CompositeOperator = 27;
pub const DifferenceCompositeOp: CompositeOperator = 26;
pub const DstOverCompositeOp: CompositeOperator = 25;
pub const DstOutCompositeOp: CompositeOperator = 24;
pub const DstInCompositeOp: CompositeOperator = 23;
pub const DstCompositeOp: CompositeOperator = 22;
pub const DstAtopCompositeOp: CompositeOperator = 21;
pub const DarkenCompositeOp: CompositeOperator = 20;
pub const CopyYellowCompositeOp: CompositeOperator = 19;
pub const CopyRedCompositeOp: CompositeOperator = 18;
pub const CopyOpacityCompositeOp: CompositeOperator = 17;
pub const CopyMagentaCompositeOp: CompositeOperator = 16;
pub const CopyGreenCompositeOp: CompositeOperator = 15;
pub const CopyCyanCompositeOp: CompositeOperator = 14;
pub const CopyCompositeOp: CompositeOperator = 13;
pub const CopyBlueCompositeOp: CompositeOperator = 12;
pub const CopyBlackCompositeOp: CompositeOperator = 11;
pub const ColorizeCompositeOp: CompositeOperator = 10;
pub const ColorDodgeCompositeOp: CompositeOperator = 9;
pub const ColorBurnCompositeOp: CompositeOperator = 8;
pub const ClearCompositeOp: CompositeOperator = 7;
pub const ChangeMaskCompositeOp: CompositeOperator = 6;
pub const BumpmapCompositeOp: CompositeOperator = 5;
pub const BlendCompositeOp: CompositeOperator = 4;
pub const AtopCompositeOp: CompositeOperator = 3;
pub const ModulusAddCompositeOp: CompositeOperator = 2;
pub const NoCompositeOp: CompositeOperator = 1;
pub const UndefinedCompositeOp: CompositeOperator = 0;
pub type GravityType = ::core::ffi::c_uint;
pub const StaticGravity: GravityType = 10;
pub const SouthEastGravity: GravityType = 9;
pub const SouthGravity: GravityType = 8;
pub const SouthWestGravity: GravityType = 7;
pub const EastGravity: GravityType = 6;
pub const CenterGravity: GravityType = 5;
pub const WestGravity: GravityType = 4;
pub const NorthEastGravity: GravityType = 3;
pub const NorthGravity: GravityType = 2;
pub const NorthWestGravity: GravityType = 1;
pub const ForgetGravity: GravityType = 0;
pub const UndefinedGravity: GravityType = 0;
pub type EndianType = ::core::ffi::c_uint;
pub const MSBEndian: EndianType = 2;
pub const LSBEndian: EndianType = 1;
pub const UndefinedEndian: EndianType = 0;
pub type InterlaceType = ::core::ffi::c_uint;
pub const PNGInterlace: InterlaceType = 7;
pub const JPEGInterlace: InterlaceType = 6;
pub const GIFInterlace: InterlaceType = 5;
pub const PartitionInterlace: InterlaceType = 4;
pub const PlaneInterlace: InterlaceType = 3;
pub const LineInterlace: InterlaceType = 2;
pub const NoInterlace: InterlaceType = 1;
pub const UndefinedInterlace: InterlaceType = 0;
pub type FilterTypes = ::core::ffi::c_uint;
pub const SentinelFilter: FilterTypes = 31;
pub const LanczosRadiusFilter: FilterTypes = 30;
pub const SplineFilter: FilterTypes = 29;
pub const CosineFilter: FilterTypes = 28;
pub const RobidouxSharpFilter: FilterTypes = 27;
pub const RobidouxFilter: FilterTypes = 26;
pub const Lanczos2SharpFilter: FilterTypes = 25;
pub const Lanczos2Filter: FilterTypes = 24;
pub const LanczosSharpFilter: FilterTypes = 23;
pub const LanczosFilter: FilterTypes = 22;
pub const LagrangeFilter: FilterTypes = 21;
pub const BartlettFilter: FilterTypes = 20;
pub const BohmanFilter: FilterTypes = 19;
pub const ParzenFilter: FilterTypes = 18;
pub const WelshFilter: FilterTypes = 17;
pub const KaiserFilter: FilterTypes = 16;
pub const SincFastFilter: FilterTypes = 15;
pub const SincFilter: FilterTypes = 14;
pub const JincFilter: FilterTypes = 13;
pub const MitchellFilter: FilterTypes = 12;
pub const CatromFilter: FilterTypes = 11;
pub const CubicFilter: FilterTypes = 10;
pub const QuadraticFilter: FilterTypes = 9;
pub const GaussianFilter: FilterTypes = 8;
pub const BlackmanFilter: FilterTypes = 7;
pub const HammingFilter: FilterTypes = 6;
pub const HanningFilter: FilterTypes = 5;
pub const HermiteFilter: FilterTypes = 4;
pub const TriangleFilter: FilterTypes = 3;
pub const BoxFilter: FilterTypes = 2;
pub const PointFilter: FilterTypes = 1;
pub const UndefinedFilter: FilterTypes = 0;
pub type ResolutionType = ::core::ffi::c_uint;
pub const PixelsPerCentimeterResolution: ResolutionType = 2;
pub const PixelsPerInchResolution: ResolutionType = 1;
pub const UndefinedResolution: ResolutionType = 0;
pub type RenderingIntent = ::core::ffi::c_uint;
pub const RelativeIntent: RenderingIntent = 4;
pub const AbsoluteIntent: RenderingIntent = 3;
pub const PerceptualIntent: RenderingIntent = 2;
pub const SaturationIntent: RenderingIntent = 1;
pub const UndefinedIntent: RenderingIntent = 0;
pub type ChromaticityInfo = _ChromaticityInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ChromaticityInfo {
    pub red_primary: PrimaryInfo,
    pub green_primary: PrimaryInfo,
    pub blue_primary: PrimaryInfo,
    pub white_point: PrimaryInfo,
}
pub type PrimaryInfo = _PrimaryInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _PrimaryInfo {
    pub x: ::core::ffi::c_double,
    pub y: ::core::ffi::c_double,
    pub z: ::core::ffi::c_double,
}
pub type OrientationType = ::core::ffi::c_uint;
pub const LeftBottomOrientation: OrientationType = 8;
pub const RightBottomOrientation: OrientationType = 7;
pub const RightTopOrientation: OrientationType = 6;
pub const LeftTopOrientation: OrientationType = 5;
pub const BottomLeftOrientation: OrientationType = 4;
pub const BottomRightOrientation: OrientationType = 3;
pub const TopRightOrientation: OrientationType = 2;
pub const TopLeftOrientation: OrientationType = 1;
pub const UndefinedOrientation: OrientationType = 0;
pub type CompressionType = ::core::ffi::c_uint;
pub const WebPCompression: CompressionType = 23;
pub const ZstdCompression: CompressionType = 22;
pub const JBIG2Compression: CompressionType = 21;
pub const JBIG1Compression: CompressionType = 20;
pub const LZMACompression: CompressionType = 19;
pub const B44ACompression: CompressionType = 18;
pub const B44Compression: CompressionType = 17;
pub const Pxr24Compression: CompressionType = 16;
pub const PizCompression: CompressionType = 15;
pub const ZipSCompression: CompressionType = 14;
pub const ZipCompression: CompressionType = 13;
pub const RLECompression: CompressionType = 12;
pub const LZWCompression: CompressionType = 11;
pub const LosslessJPEGCompression: CompressionType = 10;
pub const JPEG2000Compression: CompressionType = 9;
pub const JPEGCompression: CompressionType = 8;
pub const Group4Compression: CompressionType = 7;
pub const FaxCompression: CompressionType = 6;
pub const DXT5Compression: CompressionType = 5;
pub const DXT3Compression: CompressionType = 4;
pub const DXT1Compression: CompressionType = 3;
pub const BZipCompression: CompressionType = 2;
pub const NoCompression: CompressionType = 1;
pub const UndefinedCompression: CompressionType = 0;
pub type ColorspaceType = ::core::ffi::c_uint;
pub const LinearGRAYColorspace: ColorspaceType = 35;
pub const xyYColorspace: ColorspaceType = 34;
pub const YDbDrColorspace: ColorspaceType = 33;
pub const HCLpColorspace: ColorspaceType = 32;
pub const HSVColorspace: ColorspaceType = 31;
pub const HSIColorspace: ColorspaceType = 30;
pub const scRGBColorspace: ColorspaceType = 29;
pub const LCHuvColorspace: ColorspaceType = 28;
pub const LCHabColorspace: ColorspaceType = 27;
pub const LMSColorspace: ColorspaceType = 26;
pub const LCHColorspace: ColorspaceType = 25;
pub const HCLColorspace: ColorspaceType = 24;
pub const LuvColorspace: ColorspaceType = 23;
pub const CMYColorspace: ColorspaceType = 22;
pub const LogColorspace: ColorspaceType = 21;
pub const Rec709YCbCrColorspace: ColorspaceType = 20;
pub const Rec709LumaColorspace: ColorspaceType = 19;
pub const Rec601YCbCrColorspace: ColorspaceType = 18;
pub const Rec601LumaColorspace: ColorspaceType = 17;
pub const HWBColorspace: ColorspaceType = 16;
pub const HSLColorspace: ColorspaceType = 15;
pub const HSBColorspace: ColorspaceType = 14;
pub const sRGBColorspace: ColorspaceType = 13;
pub const CMYKColorspace: ColorspaceType = 12;
pub const YUVColorspace: ColorspaceType = 11;
pub const YPbPrColorspace: ColorspaceType = 10;
pub const YIQColorspace: ColorspaceType = 9;
pub const YCCColorspace: ColorspaceType = 8;
pub const YCbCrColorspace: ColorspaceType = 7;
pub const XYZColorspace: ColorspaceType = 6;
pub const LabColorspace: ColorspaceType = 5;
pub const OHTAColorspace: ColorspaceType = 4;
pub const TransparentColorspace: ColorspaceType = 3;
pub const GRAYColorspace: ColorspaceType = 2;
pub const RGBColorspace: ColorspaceType = 1;
pub const UndefinedColorspace: ColorspaceType = 0;
pub type Image = _Image;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ImageInfo {
    pub compression: CompressionType,
    pub orientation: OrientationType,
    pub temporary: MagickBooleanType,
    pub adjoin: MagickBooleanType,
    pub affirm: MagickBooleanType,
    pub antialias: MagickBooleanType,
    pub size: *mut ::core::ffi::c_char,
    pub extract: *mut ::core::ffi::c_char,
    pub page: *mut ::core::ffi::c_char,
    pub scenes: *mut ::core::ffi::c_char,
    pub scene: size_t,
    pub number_scenes: size_t,
    pub depth: size_t,
    pub interlace: InterlaceType,
    pub endian: EndianType,
    pub units: ResolutionType,
    pub quality: size_t,
    pub sampling_factor: *mut ::core::ffi::c_char,
    pub server_name: *mut ::core::ffi::c_char,
    pub font: *mut ::core::ffi::c_char,
    pub texture: *mut ::core::ffi::c_char,
    pub density: *mut ::core::ffi::c_char,
    pub pointsize: ::core::ffi::c_double,
    pub fuzz: ::core::ffi::c_double,
    pub background_color: PixelPacket,
    pub border_color: PixelPacket,
    pub matte_color: PixelPacket,
    pub dither: MagickBooleanType,
    pub monochrome: MagickBooleanType,
    pub colors: size_t,
    pub colorspace: ColorspaceType,
    pub type_0: ImageType,
    pub preview_type: PreviewType,
    pub group: ssize_t,
    pub ping: MagickBooleanType,
    pub verbose: MagickBooleanType,
    pub view: *mut ::core::ffi::c_char,
    pub authenticate: *mut ::core::ffi::c_char,
    pub channel: ChannelType,
    pub attributes: *mut Image,
    pub options: *mut ::core::ffi::c_void,
    pub progress_monitor: MagickProgressMonitor,
    pub client_data: *mut ::core::ffi::c_void,
    pub cache: *mut ::core::ffi::c_void,
    pub stream: StreamHandler,
    pub file: *mut FILE,
    pub blob: *mut ::core::ffi::c_void,
    pub length: size_t,
    pub magick: [::core::ffi::c_char; 4096],
    pub unique: [::core::ffi::c_char; 4096],
    pub zero: [::core::ffi::c_char; 4096],
    pub filename: [::core::ffi::c_char; 4096],
    pub debug: MagickBooleanType,
    pub tile: *mut ::core::ffi::c_char,
    pub subimage: size_t,
    pub subrange: size_t,
    pub pen: PixelPacket,
    pub signature: size_t,
    pub virtual_pixel_method: VirtualPixelMethod,
    pub transparent_color: PixelPacket,
    pub profile: *mut ::core::ffi::c_void,
    pub synchronize: MagickBooleanType,
}
pub type VirtualPixelMethod = ::core::ffi::c_uint;
pub const CheckerTileVirtualPixelMethod: VirtualPixelMethod = 17;
pub const VerticalTileEdgeVirtualPixelMethod: VirtualPixelMethod = 16;
pub const HorizontalTileEdgeVirtualPixelMethod: VirtualPixelMethod = 15;
pub const VerticalTileVirtualPixelMethod: VirtualPixelMethod = 14;
pub const HorizontalTileVirtualPixelMethod: VirtualPixelMethod = 13;
pub const WhiteVirtualPixelMethod: VirtualPixelMethod = 12;
pub const GrayVirtualPixelMethod: VirtualPixelMethod = 11;
pub const BlackVirtualPixelMethod: VirtualPixelMethod = 10;
pub const MaskVirtualPixelMethod: VirtualPixelMethod = 9;
pub const TransparentVirtualPixelMethod: VirtualPixelMethod = 8;
pub const TileVirtualPixelMethod: VirtualPixelMethod = 7;
pub const RandomVirtualPixelMethod: VirtualPixelMethod = 6;
pub const MirrorVirtualPixelMethod: VirtualPixelMethod = 5;
pub const EdgeVirtualPixelMethod: VirtualPixelMethod = 4;
pub const DitherVirtualPixelMethod: VirtualPixelMethod = 3;
pub const ConstantVirtualPixelMethod: VirtualPixelMethod = 2;
pub const BackgroundVirtualPixelMethod: VirtualPixelMethod = 1;
pub const UndefinedVirtualPixelMethod: VirtualPixelMethod = 0;
pub type StreamHandler = Option<
    unsafe extern "C" fn(*const Image, *const ::core::ffi::c_void, size_t) -> size_t,
>;
pub type PreviewType = ::core::ffi::c_uint;
pub const JPEGPreview: PreviewType = 29;
pub const CharcoalDrawingPreview: PreviewType = 28;
pub const OilPaintPreview: PreviewType = 27;
pub const WavePreview: PreviewType = 26;
pub const ImplodePreview: PreviewType = 25;
pub const SwirlPreview: PreviewType = 24;
pub const SegmentPreview: PreviewType = 23;
pub const RaisePreview: PreviewType = 22;
pub const ShadePreview: PreviewType = 21;
pub const SolarizePreview: PreviewType = 20;
pub const SpreadPreview: PreviewType = 19;
pub const EdgeDetectPreview: PreviewType = 18;
pub const ThresholdPreview: PreviewType = 17;
pub const BlurPreview: PreviewType = 16;
pub const SharpenPreview: PreviewType = 15;
pub const AddNoisePreview: PreviewType = 14;
pub const ReduceNoisePreview: PreviewType = 13;
pub const DespecklePreview: PreviewType = 12;
pub const QuantizePreview: PreviewType = 11;
pub const GrayscalePreview: PreviewType = 10;
pub const DullPreview: PreviewType = 9;
pub const SpiffPreview: PreviewType = 8;
pub const GammaPreview: PreviewType = 7;
pub const BrightnessPreview: PreviewType = 6;
pub const SaturationPreview: PreviewType = 5;
pub const HuePreview: PreviewType = 4;
pub const RollPreview: PreviewType = 3;
pub const ShearPreview: PreviewType = 2;
pub const RotatePreview: PreviewType = 1;
pub const UndefinedPreview: PreviewType = 0;
pub type ImageInfo = _ImageInfo;
pub type StorageType = ::core::ffi::c_uint;
pub const ShortPixel: StorageType = 7;
pub const QuantumPixel: StorageType = 6;
pub const LongPixel: StorageType = 5;
pub const IntegerPixel: StorageType = 4;
pub const FloatPixel: StorageType = 3;
pub const DoublePixel: StorageType = 2;
pub const CharPixel: StorageType = 1;
pub const UndefinedPixel: StorageType = 0;
pub type AlphaChannelType = ::core::ffi::c_uint;
pub const DisassociateAlphaChannel: AlphaChannelType = 14;
pub const AssociateAlphaChannel: AlphaChannelType = 13;
pub const RemoveAlphaChannel: AlphaChannelType = 12;
pub const FlattenAlphaChannel: AlphaChannelType = 11;
pub const TransparentAlphaChannel: AlphaChannelType = 10;
pub const ShapeAlphaChannel: AlphaChannelType = 9;
pub const SetAlphaChannel: AlphaChannelType = 8;
pub const ResetAlphaChannel: AlphaChannelType = 7;
pub const OpaqueAlphaChannel: AlphaChannelType = 6;
pub const ExtractAlphaChannel: AlphaChannelType = 5;
pub const DeactivateAlphaChannel: AlphaChannelType = 4;
pub const CopyAlphaChannel: AlphaChannelType = 3;
pub const BackgroundAlphaChannel: AlphaChannelType = 2;
pub const ActivateAlphaChannel: AlphaChannelType = 1;
pub const UndefinedAlphaChannel: AlphaChannelType = 0;
pub type KernelInfoType = ::core::ffi::c_uint;
pub const BinomialKernel: KernelInfoType = 37;
pub const UserDefinedKernel: KernelInfoType = 36;
pub const EuclideanKernel: KernelInfoType = 35;
pub const OctagonalKernel: KernelInfoType = 34;
pub const ManhattanKernel: KernelInfoType = 33;
pub const ChebyshevKernel: KernelInfoType = 32;
pub const SkeletonKernel: KernelInfoType = 31;
pub const ThinSEKernel: KernelInfoType = 30;
pub const ConvexHullKernel: KernelInfoType = 29;
pub const RidgesKernel: KernelInfoType = 28;
pub const LineJunctionsKernel: KernelInfoType = 27;
pub const LineEndsKernel: KernelInfoType = 26;
pub const DiagonalsKernel: KernelInfoType = 25;
pub const CornersKernel: KernelInfoType = 24;
pub const EdgesKernel: KernelInfoType = 23;
pub const PeaksKernel: KernelInfoType = 22;
pub const RingKernel: KernelInfoType = 21;
pub const CrossKernel: KernelInfoType = 20;
pub const PlusKernel: KernelInfoType = 19;
pub const DiskKernel: KernelInfoType = 18;
pub const OctagonKernel: KernelInfoType = 17;
pub const RectangleKernel: KernelInfoType = 16;
pub const SquareKernel: KernelInfoType = 15;
pub const DiamondKernel: KernelInfoType = 14;
pub const KirschKernel: KernelInfoType = 13;
pub const CompassKernel: KernelInfoType = 12;
pub const PrewittKernel: KernelInfoType = 11;
pub const RobertsKernel: KernelInfoType = 10;
pub const FreiChenKernel: KernelInfoType = 9;
pub const SobelKernel: KernelInfoType = 8;
pub const LaplacianKernel: KernelInfoType = 7;
pub const CometKernel: KernelInfoType = 6;
pub const BlurKernel: KernelInfoType = 5;
pub const LoGKernel: KernelInfoType = 4;
pub const DoGKernel: KernelInfoType = 3;
pub const GaussianKernel: KernelInfoType = 2;
pub const UnityKernel: KernelInfoType = 1;
pub const UndefinedKernel: KernelInfoType = 0;
pub type MorphologyMethod = ::core::ffi::c_uint;
pub const IterativeDistanceMorphology: MorphologyMethod = 22;
pub const VoronoiMorphology: MorphologyMethod = 21;
pub const ThickenMorphology: MorphologyMethod = 20;
pub const ThinningMorphology: MorphologyMethod = 19;
pub const HitAndMissMorphology: MorphologyMethod = 18;
pub const BottomHatMorphology: MorphologyMethod = 17;
pub const TopHatMorphology: MorphologyMethod = 16;
pub const EdgeMorphology: MorphologyMethod = 15;
pub const EdgeOutMorphology: MorphologyMethod = 14;
pub const EdgeInMorphology: MorphologyMethod = 13;
pub const SmoothMorphology: MorphologyMethod = 12;
pub const CloseIntensityMorphology: MorphologyMethod = 11;
pub const OpenIntensityMorphology: MorphologyMethod = 10;
pub const CloseMorphology: MorphologyMethod = 9;
pub const OpenMorphology: MorphologyMethod = 8;
pub const DistanceMorphology: MorphologyMethod = 7;
pub const DilateIntensityMorphology: MorphologyMethod = 6;
pub const ErodeIntensityMorphology: MorphologyMethod = 5;
pub const DilateMorphology: MorphologyMethod = 4;
pub const ErodeMorphology: MorphologyMethod = 3;
pub const CorrelateMorphology: MorphologyMethod = 2;
pub const ConvolveMorphology: MorphologyMethod = 1;
pub const UndefinedMorphology: MorphologyMethod = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct KernelInfo {
    pub type_0: KernelInfoType,
    pub width: size_t,
    pub height: size_t,
    pub x: ssize_t,
    pub y: ssize_t,
    pub values: *mut ::core::ffi::c_double,
    pub minimum: ::core::ffi::c_double,
    pub maximum: ::core::ffi::c_double,
    pub negative_range: ::core::ffi::c_double,
    pub positive_range: ::core::ffi::c_double,
    pub angle: ::core::ffi::c_double,
    pub next: *mut KernelInfo,
    pub signature: size_t,
}
pub type ImageLayerMethod = ::core::ffi::c_uint;
pub const TrimBoundsLayer: ImageLayerMethod = 16;
pub const MosaicLayer: ImageLayerMethod = 15;
pub const FlattenLayer: ImageLayerMethod = 14;
pub const MergeLayer: ImageLayerMethod = 13;
pub const CompositeLayer: ImageLayerMethod = 12;
pub const RemoveZeroLayer: ImageLayerMethod = 11;
pub const RemoveDupsLayer: ImageLayerMethod = 10;
pub const OptimizeTransLayer: ImageLayerMethod = 9;
pub const OptimizePlusLayer: ImageLayerMethod = 8;
pub const OptimizeImageLayer: ImageLayerMethod = 7;
pub const OptimizeLayer: ImageLayerMethod = 6;
pub const DisposeLayer: ImageLayerMethod = 5;
pub const CompareOverlayLayer: ImageLayerMethod = 4;
pub const CompareClearLayer: ImageLayerMethod = 3;
pub const CompareAnyLayer: ImageLayerMethod = 2;
pub const CoalesceLayer: ImageLayerMethod = 1;
pub const UndefinedLayer: ImageLayerMethod = 0;
pub type MetricType = ::core::ffi::c_uint;
pub const PerceptualHashErrorMetric: MetricType = 255;
pub const UndefinedErrorMetric: MetricType = 0;
pub const FuzzErrorMetric: MetricType = 9;
pub const NormalizedCrossCorrelationErrorMetric: MetricType = 8;
pub const RootMeanSquaredErrorMetric: MetricType = 7;
pub const PeakSignalToNoiseRatioMetric: MetricType = 6;
pub const PeakAbsoluteErrorMetric: MetricType = 5;
pub const MeanSquaredErrorMetric: MetricType = 4;
pub const MeanErrorPerPixelMetric: MetricType = 3;
pub const MeanAbsoluteErrorMetric: MetricType = 2;
pub const AbsoluteErrorMetric: MetricType = 1;
pub const UndefinedMetric: MetricType = 0;
pub type DitherMethod = ::core::ffi::c_uint;
pub const FloydSteinbergDitherMethod: DitherMethod = 3;
pub const RiemersmaDitherMethod: DitherMethod = 2;
pub const NoDitherMethod: DitherMethod = 1;
pub const UndefinedDitherMethod: DitherMethod = 0;
pub type RegistryType = ::core::ffi::c_uint;
pub const StringRegistryType: RegistryType = 3;
pub const ImageInfoRegistryType: RegistryType = 2;
pub const ImageRegistryType: RegistryType = 1;
pub const UndefinedRegistryType: RegistryType = 0;
pub type DistortImageMethod = ::core::ffi::c_uint;
pub const SentinelDistortion: DistortImageMethod = 18;
pub const ResizeDistortion: DistortImageMethod = 17;
pub const ShepardsDistortion: DistortImageMethod = 16;
pub const BarrelInverseDistortion: DistortImageMethod = 15;
pub const BarrelDistortion: DistortImageMethod = 14;
pub const Plane2CylinderDistortion: DistortImageMethod = 13;
pub const Cylinder2PlaneDistortion: DistortImageMethod = 12;
pub const DePolarDistortion: DistortImageMethod = 11;
pub const PolarDistortion: DistortImageMethod = 10;
pub const ArcDistortion: DistortImageMethod = 9;
pub const PolynomialDistortion: DistortImageMethod = 8;
pub const BilinearReverseDistortion: DistortImageMethod = 7;
pub const BilinearDistortion: DistortImageMethod = 6;
pub const BilinearForwardDistortion: DistortImageMethod = 6;
pub const PerspectiveProjectionDistortion: DistortImageMethod = 5;
pub const PerspectiveDistortion: DistortImageMethod = 4;
pub const ScaleRotateTranslateDistortion: DistortImageMethod = 3;
pub const AffineProjectionDistortion: DistortImageMethod = 2;
pub const AffineDistortion: DistortImageMethod = 1;
pub const UndefinedDistortion: DistortImageMethod = 0;
pub type SparseColorMethod = ::core::ffi::c_uint;
pub const ManhattanColorInterpolate: SparseColorMethod = 20;
pub const InverseColorInterpolate: SparseColorMethod = 19;
pub const VoronoiColorInterpolate: SparseColorMethod = 18;
pub const ShepardsColorInterpolate: SparseColorMethod = 16;
pub const PolynomialColorInterpolate: SparseColorMethod = 8;
pub const BilinearColorInterpolate: SparseColorMethod = 7;
pub const BarycentricColorInterpolate: SparseColorMethod = 1;
pub const UndefinedColorInterpolate: SparseColorMethod = 0;
pub type NoiseType = ::core::ffi::c_uint;
pub const RandomNoise: NoiseType = 7;
pub const PoissonNoise: NoiseType = 6;
pub const LaplacianNoise: NoiseType = 5;
pub const ImpulseNoise: NoiseType = 4;
pub const MultiplicativeGaussianNoise: NoiseType = 3;
pub const GaussianNoise: NoiseType = 2;
pub const UniformNoise: NoiseType = 1;
pub const UndefinedNoise: NoiseType = 0;
pub type MontageMode = ::core::ffi::c_uint;
pub const ConcatenateMode: MontageMode = 3;
pub const UnframeMode: MontageMode = 2;
pub const FrameMode: MontageMode = 1;
pub const UndefinedMode: MontageMode = 0;
pub type ResourceType = ::core::ffi::c_uint;
pub const ListLengthResource: ResourceType = 11;
pub const HeightResource: ResourceType = 10;
pub const WidthResource: ResourceType = 9;
pub const ThrottleResource: ResourceType = 8;
pub const TimeResource: ResourceType = 7;
pub const ThreadResource: ResourceType = 6;
pub const MemoryResource: ResourceType = 5;
pub const MapResource: ResourceType = 4;
pub const FileResource: ResourceType = 3;
pub const DiskResource: ResourceType = 2;
pub const AreaResource: ResourceType = 1;
pub const UndefinedResource: ResourceType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ChannelStatistics {
    pub depth: size_t,
    pub minima: ::core::ffi::c_double,
    pub maxima: ::core::ffi::c_double,
    pub sum: ::core::ffi::c_double,
    pub sum_squared: ::core::ffi::c_double,
    pub sum_cubed: ::core::ffi::c_double,
    pub sum_fourth_power: ::core::ffi::c_double,
    pub mean: ::core::ffi::c_double,
    pub variance: ::core::ffi::c_double,
    pub standard_deviation: ::core::ffi::c_double,
    pub kurtosis: ::core::ffi::c_double,
    pub skewness: ::core::ffi::c_double,
    pub entropy: ::core::ffi::c_double,
}
pub type ChannelStatistics = _ChannelStatistics;
pub type MagickEvaluateOperator = ::core::ffi::c_uint;
pub const InverseLogEvaluateOperator: MagickEvaluateOperator = 33;
pub const RootMeanSquareEvaluateOperator: MagickEvaluateOperator = 32;
pub const SumEvaluateOperator: MagickEvaluateOperator = 31;
pub const MedianEvaluateOperator: MagickEvaluateOperator = 30;
pub const ExponentialEvaluateOperator: MagickEvaluateOperator = 29;
pub const AbsEvaluateOperator: MagickEvaluateOperator = 28;
pub const MeanEvaluateOperator: MagickEvaluateOperator = 27;
pub const AddModulusEvaluateOperator: MagickEvaluateOperator = 26;
pub const SineEvaluateOperator: MagickEvaluateOperator = 25;
pub const CosineEvaluateOperator: MagickEvaluateOperator = 24;
pub const UniformNoiseEvaluateOperator: MagickEvaluateOperator = 23;
pub const PoissonNoiseEvaluateOperator: MagickEvaluateOperator = 22;
pub const MultiplicativeNoiseEvaluateOperator: MagickEvaluateOperator = 21;
pub const LaplacianNoiseEvaluateOperator: MagickEvaluateOperator = 20;
pub const ImpulseNoiseEvaluateOperator: MagickEvaluateOperator = 19;
pub const GaussianNoiseEvaluateOperator: MagickEvaluateOperator = 18;
pub const ThresholdWhiteEvaluateOperator: MagickEvaluateOperator = 17;
pub const ThresholdBlackEvaluateOperator: MagickEvaluateOperator = 16;
pub const ThresholdEvaluateOperator: MagickEvaluateOperator = 15;
pub const LogEvaluateOperator: MagickEvaluateOperator = 14;
pub const PowEvaluateOperator: MagickEvaluateOperator = 13;
pub const XorEvaluateOperator: MagickEvaluateOperator = 12;
pub const SubtractEvaluateOperator: MagickEvaluateOperator = 11;
pub const SetEvaluateOperator: MagickEvaluateOperator = 10;
pub const RightShiftEvaluateOperator: MagickEvaluateOperator = 9;
pub const OrEvaluateOperator: MagickEvaluateOperator = 8;
pub const MultiplyEvaluateOperator: MagickEvaluateOperator = 7;
pub const MinEvaluateOperator: MagickEvaluateOperator = 6;
pub const MaxEvaluateOperator: MagickEvaluateOperator = 5;
pub const LeftShiftEvaluateOperator: MagickEvaluateOperator = 4;
pub const DivideEvaluateOperator: MagickEvaluateOperator = 3;
pub const AndEvaluateOperator: MagickEvaluateOperator = 2;
pub const AddEvaluateOperator: MagickEvaluateOperator = 1;
pub const UndefinedEvaluateOperator: MagickEvaluateOperator = 0;
pub type MagickFunction = ::core::ffi::c_uint;
pub const ArctanFunction: MagickFunction = 4;
pub const ArcsinFunction: MagickFunction = 3;
pub const SinusoidFunction: MagickFunction = 2;
pub const PolynomialFunction: MagickFunction = 1;
pub const UndefinedFunction: MagickFunction = 0;
pub type StatisticType = ::core::ffi::c_uint;
pub const RootMeanSquareStatistic: StatisticType = 9;
pub const StandardDeviationStatistic: StatisticType = 8;
pub const NonpeakStatistic: StatisticType = 7;
pub const ModeStatistic: StatisticType = 6;
pub const MinimumStatistic: StatisticType = 5;
pub const MedianStatistic: StatisticType = 4;
pub const MeanStatistic: StatisticType = 3;
pub const MaximumStatistic: StatisticType = 2;
pub const GradientStatistic: StatisticType = 1;
pub const UndefinedStatistic: StatisticType = 0;
pub type PixelWand = _PixelWand;
pub type DrawingWand = _DrawingWand;
pub type PixelIterator = _PixelIterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagick_callback {
    pub thread_ctx: *mut *mut *mut ::core::ffi::c_void,
    pub user_callback: zval,
    pub previous_callback: *mut _php_imagick_callback,
}
pub type php_imagick_callback = _php_imagick_callback;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_imagick_globals {
    pub locale_fix: zend_bool,
    pub progress_monitor: zend_bool,
    pub skip_version_check: zend_bool,
    pub set_single_thread: zend_bool,
    pub allow_zero_dimension_images: zend_bool,
    pub shutdown_sleep_count: zend_long,
    pub progress_callback: *mut php_imagick_callback,
}
pub type zend_imagick_globals = _zend_imagick_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagick_object {
    pub magick_wand: *mut MagickWand,
    pub progress_monitor_name: *mut ::core::ffi::c_char,
    pub next_out_of_bound: zend_bool,
    pub zo: zend_object,
}
pub type php_imagick_object = _php_imagick_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickdraw_object {
    pub drawing_wand: *mut DrawingWand,
    pub zo: zend_object,
}
pub type php_imagickdraw_object = _php_imagickdraw_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickpixel_object {
    pub pixel_wand: *mut PixelWand,
    pub initialized_via_iterator: zend_bool,
    pub zo: zend_object,
}
pub type php_imagickpixel_object = _php_imagickpixel_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickkernel_object {
    pub kernel_info: *mut KernelInfo,
    pub zo: zend_object,
}
pub type php_imagickkernel_object = _php_imagickkernel_object;
pub type _php_imagick_class_type_t = ::core::ffi::c_uint;
pub const IMAGICKKERNEL_CLASS: _php_imagick_class_type_t = 4;
pub const IMAGICKPIXEL_CLASS: _php_imagick_class_type_t = 3;
pub const IMAGICKPIXELITERATOR_CLASS: _php_imagick_class_type_t = 2;
pub const IMAGICKDRAW_CLASS: _php_imagick_class_type_t = 1;
pub const IMAGICK_CLASS: _php_imagick_class_type_t = 0;
pub type php_imagick_class_type_t = _php_imagick_class_type_t;
pub type _php_imagick_rw_result_t = ::core::ffi::c_uint;
pub const IMAGICK_RW_PATH_IS_DIR: _php_imagick_rw_result_t = 7;
pub const IMAGICK_RW_PATH_DOES_NOT_EXIST: _php_imagick_rw_result_t = 6;
pub const IMAGICK_RW_FILENAME_TOO_LONG: _php_imagick_rw_result_t = 5;
pub const IMAGICK_RW_PERMISSION_DENIED: _php_imagick_rw_result_t = 4;
pub const IMAGICK_RW_UNDERLYING_LIBRARY: _php_imagick_rw_result_t = 3;
pub const IMAGICK_RW_OPEN_BASEDIR_ERROR: _php_imagick_rw_result_t = 2;
pub const IMAGICK_RW_SAFE_MODE_ERROR: _php_imagick_rw_result_t = 1;
pub const IMAGICK_RW_OK: _php_imagick_rw_result_t = 0;
pub type php_imagick_rw_result_t = _php_imagick_rw_result_t;
pub type ImagickFileType = ::core::ffi::c_uint;
pub const ImagickVirtualFormat: ImagickFileType = 3;
pub const ImagickUri: ImagickFileType = 2;
pub const ImagickFile: ImagickFileType = 1;
pub const ImagickUndefinedType: ImagickFileType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_imagick_file_t {
    pub type_0: ImagickFileType,
    pub absolute_path: *mut ::core::ffi::c_char,
    pub absolute_path_len: size_t,
    pub filename: [::core::ffi::c_char; 4096],
    pub filename_len: size_t,
}
pub type ImagickOperationType = ::core::ffi::c_uint;
pub const ImagickPingImageFile: ImagickOperationType = 8;
pub const ImagickReadImageFile: ImagickOperationType = 7;
pub const ImagickWriteImagesFile: ImagickOperationType = 6;
pub const ImagickWriteImageFile: ImagickOperationType = 5;
pub const ImagickWriteImages: ImagickOperationType = 4;
pub const ImagickWriteImage: ImagickOperationType = 3;
pub const ImagickPingImage: ImagickOperationType = 2;
pub const ImagickReadImage: ImagickOperationType = 1;
pub const ImagickUndefinedOperation: ImagickOperationType = 0;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    add_assoc_double_ex(arg, key, strlen(key), d);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
            (*arg).value.arr as *mut HashTable,
            index,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
pub const QuantumRange: Quantum = 65535 as ::core::ffi::c_int as Quantum;
#[inline]
unsafe extern "C" fn php_imagick_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagick_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut php_imagick_object;
}
#[inline]
unsafe extern "C" fn php_imagickdraw_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickdraw_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_imagickdraw_object;
}
#[inline]
unsafe extern "C" fn php_imagickpixel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_imagickpixel_object;
}
#[inline]
unsafe extern "C" fn php_imagickkernel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickkernel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_imagickkernel_object;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_pingImageFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut zstream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut result: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zstream,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    stream = zend_fetch_resource2_ex(
        zstream,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    result = php_imagick_stream_handler(intern, stream, ImagickPingImageFile);
    if php_zend_type_core::value_is_zero(result as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to ping image from the filehandle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        MagickSetImageFilename((*intern).magick_wand, filename);
        MagickSetLastIterator((*intern).magick_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_pingImageBlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut image_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut image_string_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut image_string,
        &raw mut image_string_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(image_string_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Empty image string passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickPingImageBlob(
        (*intern).magick_wand,
        image_string as *const ::core::ffi::c_void,
        image_string_len,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to ping image blob\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_vignetteImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut black_point: ::core::ffi::c_double = 0.;
    let mut white_point: ::core::ffi::c_double = 0.;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut black_point,
        &raw mut white_point,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickVignetteImage(
        (*intern).magick_wand,
        black_point,
        white_point,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to apply vignette filter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_transposeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickTransposeImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to transpose image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_transverseImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickTransverseImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to transverse image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_adaptiveBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAdaptiveBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to adaptive blur image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_uniqueImageColors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickUniqueImageColors((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get unique image colors\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_contrastStretchImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut black_point: ::core::ffi::c_double = 0.;
    let mut white_point: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut black_point,
        &raw mut white_point,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickContrastStretchImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        black_point,
        white_point,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to contrast strech image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageMatte(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut matte: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"getImageMatte\0" as *const u8 as *const ::core::ffi::c_char,
    );
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    matte = MagickGetImageMatte((*intern).magick_wand);
    if matte as ::core::ffi::c_uint
        == MagickTrue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageMatte(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut matte: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut matte,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageMatte((*intern).magick_wand, matte as MagickBooleanType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image matte\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_adaptiveResizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut bestfit: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|bb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut bestfit,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !php_imagick_thumbnail_dimensions(
        (*intern).magick_wand,
        bestfit,
        width,
        height,
        &raw mut new_width,
        &raw mut new_height,
        legacy,
    ) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid image geometry\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickAdaptiveResizeImage(
        (*intern).magick_wand,
        new_width as size_t,
        new_height as size_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to adaptive resize image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sketchImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut angle: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut angle,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSketchImage((*intern).magick_wand, sigma, radius, angle);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sketch image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_shadeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut azimuth: ::core::ffi::c_double = 0.;
    let mut elevation: ::core::ffi::c_double = 0.;
    let mut gray: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"bdd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gray,
        &raw mut azimuth,
        &raw mut elevation,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickShadeImage(
        (*intern).magick_wand,
        gray as MagickBooleanType,
        azimuth,
        elevation,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to shade image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getSizeOffset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut offset: ssize_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickGetSizeOffset((*intern).magick_wand, &raw mut offset);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get size offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = offset as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setSizeOffset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut offset: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetSizeOffset(
        (*intern).magick_wand,
        columns as size_t,
        rows as size_t,
        offset as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set size offset\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_adaptiveSharpenImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAdaptiveSharpenImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to adaptive sharpen image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_randomThresholdImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut low: ::core::ffi::c_double = 0.;
    let mut high: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut low,
        &raw mut high,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRandomThresholdImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        low,
        high,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to random threshold image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_roundCornersImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut old_locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut x_rounding: ::core::ffi::c_double = 0.;
    let mut y_rounding: ::core::ffi::c_double = 0.;
    let mut draw: *mut DrawingWand = ::core::ptr::null_mut::<DrawingWand>();
    let mut mask_image: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut color: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image_width: ::core::ffi::c_long = 0;
    let mut image_height: ::core::ffi::c_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut stroke_width: ::core::ffi::c_double = 10 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut displace: ::core::ffi::c_double = 5 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut correction: ::core::ffi::c_double = -(6 as ::core::ffi::c_int)
        as ::core::ffi::c_double;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|ddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x_rounding,
        &raw mut y_rounding,
        &raw mut stroke_width,
        &raw mut displace,
        &raw mut correction,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    image_width = MagickGetImageWidth((*intern).magick_wand) as ::core::ffi::c_long;
    image_height = MagickGetImageHeight((*intern).magick_wand) as ::core::ffi::c_long;
    if php_zend_type_core::value_is_zero(image_width) || php_zend_type_core::value_is_zero(image_height) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to round corners on empty image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickSetImageMatte((*intern).magick_wand, MagickTrue);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to set image matte\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    color = NewPixelWand();
    if php_zend_type_core::ptr_is_absent(color.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to allocate PixelWand structure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    draw = NewDrawingWand();
    if php_zend_type_core::ptr_is_absent(draw.is_null()) {
        DestroyPixelWand(color);
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to allocate DrawingWand structure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    mask_image = NewMagickWand();
    if php_zend_type_core::ptr_is_absent(mask_image.is_null()) {
        DestroyPixelWand(color);
        DestroyDrawingWand(draw);
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to allocate MagickWand structure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = PixelSetColor(
        color,
        b"transparent\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to set pixel color\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickNewImage(
        mask_image,
        image_width as size_t,
        image_height as size_t,
        color,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to allocate mask image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    MagickSetImageBackgroundColor(mask_image, color);
    status = PixelSetColor(color, b"white\0" as *const u8 as *const ::core::ffi::c_char);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to set pixel color\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    DrawSetFillColor(draw, color);
    status = PixelSetColor(color, b"black\0" as *const u8 as *const ::core::ffi::c_char);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to set pixel color\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    DrawSetStrokeColor(draw, color);
    DrawSetStrokeWidth(draw, stroke_width);
    DrawRoundRectangle(
        draw,
        displace,
        displace,
        image_width as ::core::ffi::c_double + correction,
        image_height as ::core::ffi::c_double + correction,
        x_rounding,
        y_rounding,
    );
    old_locale = php_imagick_set_locale();
    status = MagickDrawImage(mask_image, draw);
    php_imagick_restore_locale(old_locale);
    if php_zend_type_core::ptr_is_present(old_locale.is_null()) {
        _efree(old_locale as *mut ::core::ffi::c_void);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to draw on image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickCompositeImage(
        (*intern).magick_wand,
        mask_image,
        DstInCompositeOp,
        0 as ssize_t,
        0 as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present(color.is_null()) {
            color = DestroyPixelWand(color);
        }
        if php_zend_type_core::ptr_is_present(draw.is_null()) {
            draw = DestroyDrawingWand(draw);
        }
        if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
            mask_image = DestroyMagickWand(mask_image);
        }
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to composite image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(color.is_null()) {
        color = DestroyPixelWand(color);
    }
    if php_zend_type_core::ptr_is_present(draw.is_null()) {
        draw = DestroyDrawingWand(draw);
    }
    if php_zend_type_core::ptr_is_present(mask_image.is_null()) {
        mask_image = DestroyMagickWand(mask_image);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getIteratorIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickGetIteratorIndex((*intern).magick_wand) as MagickBooleanType;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = status as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setIteratorIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut index: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetIteratorIndex((*intern).magick_wand, index as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set iterator index\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_transformImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut crop: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut geometry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut crop_len: size_t = 0;
    let mut geometry_len: size_t = 0;
    let mut transformed: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut crop,
        &raw mut crop_len,
        &raw mut geometry,
        &raw mut geometry_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    transformed = MagickTransformImage((*intern).magick_wand, crop, geometry);
    if php_zend_type_core::ptr_is_absent(transformed.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Transforming image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, transformed);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut opacity: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageOpacity((*intern).magick_wand, opacity);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image opacity\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_orderedPosterizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut map: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut map_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut map,
        &raw mut map_len,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickOrderedPosterizeImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        map,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to posterize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_polaroidImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut angle: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Od\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
        &raw mut angle,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    status = MagickPolaroidImage((*intern).magick_wand, (*internd).drawing_wand, angle);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to polaroid image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageProperty(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    value = MagickGetImageProperty((*intern).magick_wand, name);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            MagickRelinquishMemory(value as *mut ::core::ffi::c_void);
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageProperty(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut value_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageProperty((*intern).magick_wand, name, value);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image property\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_deleteImageProperty(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut image: *mut Image = ::core::ptr::null_mut::<Image>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    image = GetImageFromMagickWand((*intern).magick_wand);
    status = DeleteImageProperty(image, name);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_identifyFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut embedText: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut embedText_len: size_t = 0;
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut image_info: *mut ImageInfo = ::core::ptr::null_mut::<ImageInfo>();
    let mut image: *mut Image = ::core::ptr::null_mut::<Image>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut embedText,
        &raw mut embedText_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    image_info = AcquireImageInfo();
    image = GetImageFromMagickWand((*intern).magick_wand);
    result = InterpretImageProperties(image_info, image, embedText);
    image_info = DestroyImageInfo(image_info);
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        let mut _s: *const ::core::ffi::c_char = result;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            MagickRelinquishMemory(result as *mut ::core::ffi::c_void);
            result = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageInterpolateMethod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut interpolate: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    interpolate = MagickGetImageInterpolateMethod((*intern).magick_wand)
        as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = interpolate as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageInterpolateMethod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut interpolate: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut interpolate,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageInterpolateMethod(
        (*intern).magick_wand,
        interpolate as InterpolatePixelMethod,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set the image interpolate method\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_linearStretchImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut blackPoint: ::core::ffi::c_double = 0.;
    let mut whitePoint: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut blackPoint,
        &raw mut whitePoint,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickLinearStretchImage((*intern).magick_wand, blackPoint, whitePoint);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to linear strech image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageLength(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut length: MagickSizeType = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageLength((*intern).magick_wand, &raw mut length);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to acquire image length\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = length as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_extentImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickExtentImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to extent image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageOrientation(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageOrientation((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageOrientation(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut orientation: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut orientation,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageOrientation(
        (*intern).magick_wand,
        orientation as OrientationType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image orientation\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_paintFloodfillImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut fill_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut border_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut fill_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut border_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut fill_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut border_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"paintFloodfillImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zdzll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_param,
        &raw mut fuzz,
        &raw mut border_param,
        &raw mut x,
        &raw mut y,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    fill_wand = php_imagick_zval_to_pixelwand(
        fill_param,
        IMAGICK_CLASS,
        &raw mut fill_allocated,
    );
    if php_zend_type_core::ptr_is_absent(fill_wand.is_null()) {
        return;
    }
    if zval_get_type(border_param) as ::core::ffi::c_int == IS_NULL {
        status = MagickPaintFloodfillImage(
            (*intern).magick_wand,
            channel as ChannelType,
            fill_wand,
            fuzz,
            ::core::ptr::null::<PixelWand>(),
            x as ssize_t,
            y as ssize_t,
        );
    } else {
        border_wand = php_imagick_zval_to_pixelwand(
            border_param,
            IMAGICK_CLASS,
            &raw mut border_allocated,
        );
        if php_zend_type_core::ptr_is_absent(border_wand.is_null()) {
            if fill_allocated {
                DestroyPixelWand(fill_wand);
            }
            return;
        }
        status = MagickPaintFloodfillImage(
            (*intern).magick_wand,
            channel as ChannelType,
            fill_wand,
            fuzz,
            border_wand,
            x as ssize_t,
            y as ssize_t,
        );
    }
    if fill_allocated {
        DestroyPixelWand(fill_wand);
    }
    if php_zend_type_core::ptr_is_present(border_wand.is_null()) {
        DestroyPixelWand(border_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to paint floodfill image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clutImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut php_lookup: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    php_lookup = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*php_lookup).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickClutImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        (*php_lookup).magick_wand,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to replace colors in the image from a color lookup table\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageProperties(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut values: zend_bool = 1 as ::core::ffi::c_int != 0;
    let mut pattern: *mut ::core::ffi::c_char = b"*\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut properties: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut property: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pattern_len: size_t = 0;
    let mut i: ::core::ffi::c_ulong = 0;
    let mut properties_count: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|sb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_len,
        &raw mut values,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    properties = MagickGetImageProperties(
        (*intern).magick_wand,
        pattern,
        &raw mut properties_count,
    );
    if php_zend_type_core::ptr_is_absent(properties.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to get image properties\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if values {
        i = 0 as ::core::ffi::c_ulong;
        while (i as size_t) < properties_count {
            property = MagickGetImageProperty(
                (*intern).magick_wand,
                *properties.offset(i as isize),
            );
            add_assoc_string(return_value, *properties.offset(i as isize), property);
            if php_zend_type_core::ptr_is_present(property.is_null()) {
                MagickRelinquishMemory(property as *mut ::core::ffi::c_void);
                property = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0 as ::core::ffi::c_ulong;
        while (i as size_t) < properties_count {
            add_next_index_string(return_value, *properties.offset(i as isize));
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present(properties.is_null()) {
        MagickRelinquishMemory(properties as *mut ::core::ffi::c_void);
        properties = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageProfiles(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut values: zend_bool = 1 as ::core::ffi::c_int != 0;
    let mut pattern: *mut ::core::ffi::c_char = b"*\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut profiles: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut profile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pattern_len: size_t = 0;
    let mut i: ::core::ffi::c_ulong = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut length: size_t = 0;
    let mut profiles_count: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|sb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_len,
        &raw mut values,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    profiles = MagickGetImageProfiles(
        (*intern).magick_wand,
        pattern,
        &raw mut profiles_count,
    );
    if php_zend_type_core::ptr_is_absent(profiles.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to get image profiles\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if values {
        i = 0 as ::core::ffi::c_ulong;
        while (i as size_t) < profiles_count {
            profile = MagickGetImageProfile(
                (*intern).magick_wand,
                *profiles.offset(i as isize),
                &raw mut length,
            ) as *mut ::core::ffi::c_char;
            add_assoc_stringl(
                return_value,
                *profiles.offset(i as isize),
                profile,
                length,
            );
            if php_zend_type_core::ptr_is_present(profile.is_null()) {
                MagickRelinquishMemory(profile as *mut ::core::ffi::c_void);
                profile = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0 as ::core::ffi::c_ulong;
        while (i as size_t) < profiles_count {
            add_next_index_string(return_value, *profiles.offset(i as isize));
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present(profiles.is_null()) {
        MagickRelinquishMemory(profiles as *mut ::core::ffi::c_void);
        profiles = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_distortImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut arguments: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut distort_method: zend_long = 0;
    let mut elements: zend_long = 0;
    let mut bestfit: zend_bool = false;
    let mut arg_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lab\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut distort_method,
        &raw mut arg_array,
        &raw mut bestfit,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    arguments = php_imagick_zval_to_double_array(arg_array, &raw mut elements);
    if php_zend_type_core::ptr_is_absent(arguments.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Can't read argument array\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickDistortImage(
        (*intern).magick_wand,
        distort_method as DistortImageMethod,
        elements as size_t,
        arguments,
        bestfit as MagickBooleanType,
    );
    _efree(arguments as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to distort the image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_writeImageFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut zstream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut result: zend_bool = false;
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut format_len: size_t = 0;
    let mut orig_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zstream,
        &raw mut format,
        &raw mut format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        orig_name = MagickGetImageFilename((*intern).magick_wand);
        zend_spprintf(
            &raw mut buffer,
            0 as size_t,
            b"%s:\0" as *const u8 as *const ::core::ffi::c_char,
            format,
        );
        MagickSetImageFilename((*intern).magick_wand, buffer);
        _efree(buffer as *mut ::core::ffi::c_void);
    }
    stream = zend_fetch_resource2_ex(
        zstream,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    result = php_imagick_stream_handler(intern, stream, ImagickWriteImageFile);
    if php_zend_type_core::ptr_is_present(orig_name.is_null()) {
        MagickSetImageFilename((*intern).magick_wand, orig_name);
        MagickRelinquishMemory(orig_name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_zero(result as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to write image to the filehandle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_writeImagesFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut zstream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut result: zend_bool = false;
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut format_len: size_t = 0;
    let mut orig_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zstream,
        &raw mut format,
        &raw mut format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        orig_name = MagickGetImageFilename((*intern).magick_wand);
        zend_spprintf(
            &raw mut buffer,
            0 as size_t,
            b"%s:\0" as *const u8 as *const ::core::ffi::c_char,
            format,
        );
        MagickSetImageFilename((*intern).magick_wand, buffer);
        _efree(buffer as *mut ::core::ffi::c_void);
    }
    stream = zend_fetch_resource2_ex(
        zstream,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    result = php_imagick_stream_handler(intern, stream, ImagickWriteImagesFile);
    if php_zend_type_core::ptr_is_present(orig_name.is_null()) {
        MagickSetImageFilename((*intern).magick_wand, orig_name);
        MagickRelinquishMemory(orig_name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_zero(result as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to write images to the filehandle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_resetImagePage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut page: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut page_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut page,
        &raw mut page_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickResetImagePage((*intern).magick_wand, page);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to reset image page\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageClipMask(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickGetImageClipMask((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image clip mask\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageClipMask(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut clip_mask: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    clip_mask = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*clip_mask).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageClipMask((*intern).magick_wand, (*clip_mask).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image clip mask\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_animateImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut server_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut server_name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut server_name,
        &raw mut server_name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickSetFirstIterator((*intern).magick_wand);
    status = MagickAnimateImages((*intern).magick_wand, server_name);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to animate images\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_recolorImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut num_elements: zend_long = 0;
    let mut matrix: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut order: ::core::ffi::c_ulong = 0;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"recolorImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut matrix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    array = php_imagick_zval_to_double_array(matrix, &raw mut num_elements);
    if php_zend_type_core::ptr_is_absent(array.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The map contains disallowed characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    order = sqrt(num_elements as ::core::ffi::c_double) as ::core::ffi::c_ulong;
    if order.wrapping_mul(order) != num_elements as ::core::ffi::c_ulong {
        _efree(array as *mut ::core::ffi::c_void);
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The color matrix must contain a square number of elements\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickRecolorImage((*intern).magick_wand, order as size_t, array);
    _efree(array as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to recolor image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setFont(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut font: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut absolute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut font_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut font,
        &raw mut font_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(font_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Can not set empty font\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !php_imagick_check_font(font, font_len as ::core::ffi::c_int) {
        absolute = expand_filepath(font, ::core::ptr::null_mut::<::core::ffi::c_char>());
        if php_zend_type_core::ptr_is_absent(absolute.is_null()) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Unable to set font\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        rc = php_imagick_file_access_check(absolute);
        if rc as ::core::ffi::c_uint
            != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, absolute);
            _efree(absolute as *mut ::core::ffi::c_void);
            return;
        }
        status = MagickSetFont((*intern).magick_wand, absolute);
        _efree(absolute as *mut ::core::ffi::c_void);
    } else {
        status = MagickSetFont((*intern).magick_wand, font);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set font\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getFont(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut font: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    font = MagickGetFont((*intern).magick_wand);
    if php_zend_type_core::ptr_is_present(font.is_null()) {
        let mut _s: *const ::core::ffi::c_char = font;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(font.is_null()) {
            MagickRelinquishMemory(font as *mut ::core::ffi::c_void);
            font = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setPointSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut point_size: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut point_size,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetPointsize((*intern).magick_wand, point_size);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set point size\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getPointSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = MagickGetPointsize((*intern).magick_wand);
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_mergeImageLayers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut layer_method: zend_long = 0;
    let mut merged: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut layer_method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickSetFirstIterator((*intern).magick_wand);
    merged = MagickMergeImageLayers(
        (*intern).magick_wand,
        layer_method as ImageLayerMethod,
    );
    if php_zend_type_core::ptr_is_absent(merged.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to merge image layers\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, merged);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_floodfillPaintImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut fill_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut border_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut invert: zend_bool = false;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut fill_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut border_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut fill_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut border_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zdzllb|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_param,
        &raw mut fuzz,
        &raw mut border_param,
        &raw mut x,
        &raw mut y,
        &raw mut invert,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    fill_wand = php_imagick_zval_to_pixelwand(
        fill_param,
        IMAGICK_CLASS,
        &raw mut fill_allocated,
    );
    if php_zend_type_core::ptr_is_absent(fill_wand.is_null()) {
        return;
    }
    border_wand = php_imagick_zval_to_pixelwand(
        border_param,
        IMAGICK_CLASS,
        &raw mut border_allocated,
    );
    if php_zend_type_core::ptr_is_absent(border_wand.is_null()) {
        if fill_allocated {
            fill_wand = DestroyPixelWand(fill_wand);
        }
        return;
    }
    status = MagickFloodfillPaintImage(
        (*intern).magick_wand,
        channel as ChannelType,
        fill_wand,
        fuzz,
        border_wand,
        x as ssize_t,
        y as ssize_t,
        invert as MagickBooleanType,
    );
    if fill_allocated {
        fill_wand = DestroyPixelWand(fill_wand);
    }
    if border_allocated {
        border_wand = DestroyPixelWand(border_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to floodfill paint image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_opaquePaintImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut fill_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut target_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut invert: zend_bool = false;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut fill_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut target_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut fill_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut target_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zzdb|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_param,
        &raw mut target_param,
        &raw mut fuzz,
        &raw mut invert,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    fill_wand = php_imagick_zval_to_pixelwand(
        fill_param,
        IMAGICK_CLASS,
        &raw mut fill_allocated,
    );
    if php_zend_type_core::ptr_is_absent(fill_wand.is_null()) {
        return;
    }
    target_wand = php_imagick_zval_to_pixelwand(
        target_param,
        IMAGICK_CLASS,
        &raw mut target_allocated,
    );
    if php_zend_type_core::ptr_is_absent(target_wand.is_null()) {
        if fill_allocated {
            DestroyPixelWand(fill_wand);
        }
        return;
    }
    status = MagickOpaquePaintImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        fill_wand,
        target_wand,
        fuzz,
        invert as MagickBooleanType,
    );
    if fill_allocated {
        DestroyPixelWand(fill_wand);
    }
    if target_allocated {
        DestroyPixelWand(target_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to opaque paint image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_transparentPaintImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut target_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut invert: zend_bool = false;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut target_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut target_allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zddb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut target_param,
        &raw mut alpha,
        &raw mut fuzz,
        &raw mut invert,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    target_wand = php_imagick_zval_to_pixelwand(
        target_param,
        IMAGICK_CLASS,
        &raw mut target_allocated,
    );
    if php_zend_type_core::ptr_is_absent(target_wand.is_null()) {
        return;
    }
    status = MagickTransparentPaintImage(
        (*intern).magick_wand,
        target_wand,
        alpha,
        fuzz,
        invert as MagickBooleanType,
    );
    if target_allocated {
        target_wand = DestroyPixelWand(target_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to paint transparent image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageAlphaChannel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut alpha_channel: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut alpha_channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageAlphaChannel(
        (*intern).magick_wand,
        alpha_channel as AlphaChannelType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image alpha channel\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_liquidRescaleImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut cols: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut delta_x: ::core::ffi::c_double = 0.;
    let mut rigidity: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lldd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut cols,
        &raw mut rows,
        &raw mut delta_x,
        &raw mut rigidity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickLiquidRescaleImage(
        (*intern).magick_wand,
        cols as size_t,
        rows as size_t,
        delta_x,
        rigidity,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to liquid rescale image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_decipherImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut passphrase: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut passphrase_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut passphrase,
        &raw mut passphrase_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDecipherImage((*intern).magick_wand, passphrase);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to decipher image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_encipherImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut passphrase: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut passphrase_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut passphrase,
        &raw mut passphrase_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEncipherImage((*intern).magick_wand, passphrase);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to encipher image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut gravity: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gravity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if MagickSetGravity((*intern).magick_wand, gravity as GravityType)
        as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set gravity\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetGravity((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelRange(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = 0;
    let mut maxima: ::core::ffi::c_double = 0.;
    let mut minima: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if MagickGetImageChannelRange(
        (*intern).magick_wand,
        channel as ChannelType,
        &raw mut minima,
        &raw mut maxima,
    ) as ::core::ffi::c_uint == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get channel range\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(
        return_value,
        b"minima\0" as *const u8 as *const ::core::ffi::c_char,
        minima,
    );
    add_assoc_double(
        return_value,
        b"maxima\0" as *const u8 as *const ::core::ffi::c_char,
        maxima,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageAlphaChannel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if MagickGetImageAlphaChannel((*intern).magick_wand)
        as ::core::ffi::c_uint != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelDistortions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_reference: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut reference_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut distortion: ::core::ffi::c_double = 0.;
    let mut metric: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut reference_param,
        php_imagick_sc_entry,
        &raw mut metric,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_reference = php_imagick_fetch_object(
        (*reference_param).value.obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern_reference).magick_wand)
        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageChannelDistortion(
        (*intern).magick_wand,
        (*intern_reference).magick_wand,
        channel as ChannelType,
        metric as MetricType,
        &raw mut distortion,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image channel distortion metrics\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = distortion;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageGravity((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut gravity: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gravity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageGravity((*intern).magick_wand, gravity as GravityType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image gravity\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_importImagePixels(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut long_array: *mut zend_long = ::core::ptr::null_mut::<zend_long>();
    let mut char_array: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut storage: zend_long = 0;
    let mut num_elements: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut map_len: size_t = 0;
    let mut map: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pixels: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut array: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llllsla\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut width,
        &raw mut height,
        &raw mut map,
        &raw mut map_len,
        &raw mut storage,
        &raw mut pixels,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(x) || php_zend_type_core::value_is_negative(y) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The coordinates must be non-negative\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonpositive(width) || php_zend_type_core::value_is_nonpositive(height) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The width and height must be greater than zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    array = (*pixels).value.arr as *mut HashTable;
    if zend_hash_num_elements(array) as size_t
        != ((width * height) as size_t).wrapping_mul(map_len)
    {
        zend_throw_exception_ex(
            php_imagick_exception_class_entry,
            0 as zend_long,
            b"The map contains incorrect number of elements. Expected %ld, array has %u\0"
                as *const u8 as *const ::core::ffi::c_char,
            ((width * height) as size_t).wrapping_mul(map_len),
            zend_hash_num_elements(array),
        );
        return;
    } else if !php_imagick_validate_map(map) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The map contains disallowed characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    match storage {
        3 | 2 => {
            storage = DoublePixel as ::core::ffi::c_int as zend_long;
            double_array = php_imagick_zval_to_double_array(
                pixels,
                &raw mut num_elements,
            );
            if php_zend_type_core::ptr_is_absent(double_array.is_null()) {
                php_imagick_throw_exception(
                    IMAGICK_CLASS,
                    b"The map must contain only numeric values\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            status = MagickImportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                storage as StorageType,
                double_array as *const ::core::ffi::c_void,
            );
            _efree(double_array as *mut ::core::ffi::c_void);
        }
        7 | 4 | 5 => {
            storage = LongPixel as ::core::ffi::c_int as zend_long;
            long_array = php_imagick_zval_to_long_array(pixels, &raw mut num_elements);
            if php_zend_type_core::ptr_is_absent(long_array.is_null()) {
                php_imagick_throw_exception(
                    IMAGICK_CLASS,
                    b"The map must contain only numeric values\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            status = MagickImportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                storage as StorageType,
                long_array as *const ::core::ffi::c_void,
            );
            _efree(long_array as *mut ::core::ffi::c_void);
        }
        1 => {
            char_array = php_imagick_zval_to_char_array(pixels, &raw mut num_elements);
            if php_zend_type_core::ptr_is_absent(char_array.is_null()) {
                php_imagick_throw_exception(
                    IMAGICK_CLASS,
                    b"The character array contains incorrect values\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            status = MagickImportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                storage as StorageType,
                char_array as *const ::core::ffi::c_void,
            );
            _efree(char_array as *mut ::core::ffi::c_void);
        }
        _ => {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Unknown storage format\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to import image pixels\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_deskewImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut threshold: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut threshold,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDeskewImage((*intern).magick_wand, threshold);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to deskew image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_segmentImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut colorspace: zend_long = 0;
    let mut verbose: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut cluster_threshold: ::core::ffi::c_double = 0.;
    let mut smooth_threshold: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ldd|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut colorspace,
        &raw mut cluster_threshold,
        &raw mut smooth_threshold,
        &raw mut verbose,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSegmentImage(
        (*intern).magick_wand,
        colorspace as ColorspaceType,
        verbose as MagickBooleanType,
        cluster_threshold,
        smooth_threshold,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to segment image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sparseColorImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut num_elements: zend_long = 0;
    let mut sparse_method: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut arguments: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"la|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sparse_method,
        &raw mut arguments,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    double_array = php_imagick_zval_to_double_array(arguments, &raw mut num_elements);
    if php_zend_type_core::ptr_is_absent(double_array.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The map must contain only numeric values\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickSparseColorImage(
        (*intern).magick_wand,
        channel as ChannelType,
        sparse_method as SparseColorMethod,
        num_elements as size_t,
        double_array,
    );
    _efree(double_array as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sparse color image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_remapImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_remap: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut dither_method: zend_long = 0;
    let mut remap_param: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut remap_param,
        php_imagick_sc_entry,
        &raw mut dither_method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_remap = php_imagick_fetch_object(
        (*remap_param).value.obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern_remap).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRemapImage(
        (*intern).magick_wand,
        (*intern_remap).magick_wand,
        dither_method as DitherMethod,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to remap image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_exportImagePixels(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut storage: zend_long = 0;
    let mut map: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut map_size: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut map_len: size_t = 0;
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut float_array: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<
        ::core::ffi::c_float,
    >();
    let mut char_array: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut short_array: *mut ::core::ffi::c_ushort = ::core::ptr::null_mut::<
        ::core::ffi::c_ushort,
    >();
    let mut long_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut quantum_array: *mut Quantum = ::core::ptr::null_mut::<Quantum>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llllsl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut width,
        &raw mut height,
        &raw mut map,
        &raw mut map_len,
        &raw mut storage,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(x) || php_zend_type_core::value_is_negative(y) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The coordinates must be non-negative\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonpositive(width) || php_zend_type_core::value_is_nonpositive(height) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The width and height must be greater than zero\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !php_imagick_validate_map(map) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The map contains disallowed characters\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    map_size = map_len.wrapping_mul(width as size_t).wrapping_mul(height as size_t)
        as ::core::ffi::c_int;
    match storage {
        3 => {
            float_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_float>() as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_float;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                FloatPixel,
                float_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = return_value;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_double(
                        return_value,
                        *float_array.offset(i as isize) as ::core::ffi::c_double,
                    );
                    i += 1;
                }
                _efree(float_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        2 => {
            double_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_double>() as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_double;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                DoublePixel,
                double_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr_0: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_0: *mut zval = return_value;
                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_double(
                        return_value,
                        *double_array.offset(i as isize),
                    );
                    i += 1;
                }
                _efree(double_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        7 => {
            short_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_ushort>() as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_ushort>() as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_ushort>() as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_ushort>() as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_ushort;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                ShortPixel,
                short_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr_1: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_1: *mut zval = return_value;
                (*__z_1).value.arr = __arr_1 as *mut zend_array;
                (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_long(
                        return_value,
                        *short_array.offset(i as isize) as zend_long,
                    );
                    i += 1;
                }
                _efree(short_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        4 | 5 => {
            long_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_uint;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                LongPixel,
                long_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr_2: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_2: *mut zval = return_value;
                (*__z_2).value.arr = __arr_2 as *mut zend_array;
                (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_long(
                        return_value,
                        *long_array.offset(i as isize) as zend_long,
                    );
                    i += 1;
                }
                _efree(long_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        1 => {
            char_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_uchar;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                CharPixel,
                char_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr_3: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_3: *mut zval = return_value;
                (*__z_3).value.arr = __arr_3 as *mut zend_array;
                (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_long(
                        return_value,
                        *char_array.offset(i as isize) as ::core::ffi::c_int as zend_long,
                    );
                    i += 1;
                }
                _efree(char_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        6 => {
            quantum_array = (if 0 != 0 {
                if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (map_size as usize)
                    .wrapping_mul(::core::mem::size_of::<Quantum>() as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (map_size as size_t)
                            .wrapping_mul(::core::mem::size_of::<Quantum>() as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (map_size as size_t)
                            .wrapping_mul(::core::mem::size_of::<Quantum>() as size_t),
                    )
                }
            } else {
                _emalloc(
                    (map_size as size_t)
                        .wrapping_mul(::core::mem::size_of::<Quantum>() as size_t),
                )
            }) as *mut Quantum;
            status = MagickExportImagePixels(
                (*intern).magick_wand,
                x as ssize_t,
                y as ssize_t,
                width as size_t,
                height as size_t,
                map,
                QuantumPixel,
                quantum_array as *mut ::core::ffi::c_void,
            );
            if status as ::core::ffi::c_uint
                != MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __arr_4: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_4: *mut zval = return_value;
                (*__z_4).value.arr = __arr_4 as *mut zend_array;
                (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_int;
                while i < map_size {
                    add_next_index_long(
                        return_value,
                        *quantum_array.offset(i as isize) as zend_long,
                    );
                    i += 1;
                }
                _efree(quantum_array as *mut ::core::ffi::c_void);
                return;
            }
        }
        _ => {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Unknown pixel type \0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to export image pixels\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelKurtosis(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut kurtosis: ::core::ffi::c_double = 0.;
    let mut skewness: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageChannelKurtosis(
        (*intern).magick_wand,
        channel as ChannelType,
        &raw mut kurtosis,
        &raw mut skewness,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image channel kurtosis\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(
        return_value,
        b"kurtosis\0" as *const u8 as *const ::core::ffi::c_char,
        kurtosis,
    );
    add_assoc_double(
        return_value,
        b"skewness\0" as *const u8 as *const ::core::ffi::c_char,
        skewness,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_functionImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut arguments: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut func: zend_long = 0;
    let mut num_elements: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"la|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut func,
        &raw mut arguments,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    array = php_imagick_zval_to_double_array(arguments, &raw mut num_elements);
    if php_zend_type_core::ptr_is_absent(array.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The arguments array contains disallowed characters or is empty.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickFunctionImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        func as MagickFunction,
        num_elements as size_t,
        array,
    );
    _efree(array as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to execute function on the image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_transformImageColorspace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut colorspace: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut colorspace,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickTransformImageColorspace(
        (*intern).magick_wand,
        colorspace as ColorspaceType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to transform image colorspace\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_haldClutImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut hald: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    hald = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*hald).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickHaldClutImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        (*hald).magick_wand,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to hald clut image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_autoLevelImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAutoLevelImageChannel((*intern).magick_wand, channel as ChannelType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to autolevel image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_blueShiftImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut factor: ::core::ffi::c_double = 1.5f64;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut factor,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickBlueShiftImage((*intern).magick_wand, factor);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to blue shift image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageArtifact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut artifact: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut artifact_len: size_t = 0;
    let mut value_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut artifact,
        &raw mut artifact_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageArtifact((*intern).magick_wand, artifact, value);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image artifact\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageArtifact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut artifact: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut artifact_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut artifact,
        &raw mut artifact_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    value = MagickGetImageArtifact((*intern).magick_wand, artifact);
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            MagickRelinquishMemory(value as *mut ::core::ffi::c_void);
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_deleteImageArtifact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut artifact: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut artifact_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut artifact,
        &raw mut artifact_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDeleteImageArtifact((*intern).magick_wand, artifact);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to delete image artifact\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getColorspace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetColorspace((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setColorspace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut colorspace: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut colorspace,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetColorspace((*intern).magick_wand, colorspace as ColorspaceType);
    (*return_value).u1.type_info = (if status as ::core::ffi::c_uint
        == MagickTrue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clampImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickClampImageChannel((*intern).magick_wand, channel as ChannelType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to clamp image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_smushImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut stack: zend_bool = false;
    let mut offset: zend_long = 0;
    let mut retwand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"bl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut stack,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    retwand = MagickSmushImages(
        (*intern).magick_wand,
        (if php_zend_type_core::value_is_nonzero(stack as ::core::ffi::c_int) {
            MagickTrue as ::core::ffi::c_int
        } else {
            MagickFalse as ::core::ffi::c_int
        }) as MagickBooleanType,
        offset as ssize_t,
    );
    if php_zend_type_core::ptr_is_absent(retwand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to smush images\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, retwand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut files: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pzval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|z!/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut files,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(files.is_null()) {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if zval_get_type(files) as ::core::ffi::c_int == IS_LONG
        || zval_get_type(files) as ::core::ffi::c_int == IS_DOUBLE
    {
        if zval_get_type(files) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(files as *mut zval);
        }
    }
    if zval_get_type(files) as ::core::ffi::c_int == IS_STRING {
        let mut file: php_imagick_file_t = php_imagick_file_t {
            type_0: ImagickUndefinedType,
            absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            absolute_path_len: 0,
            filename: [0; 4096],
            filename_len: 0,
        };
        if !php_imagick_file_init(
            &raw mut file,
            &raw mut (*(*files).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*files).value.str_0).len,
        ) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        rc = php_imagick_read_file(intern, &raw mut file, ImagickReadImage);
        php_imagick_file_deinit(&raw mut file);
        if rc as ::core::ffi::c_uint
            != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_rw_fail_to_exception(
                (*intern).magick_wand,
                rc,
                &raw mut (*(*files).value.str_0).val as *mut ::core::ffi::c_char,
            );
            return;
        }
    } else if zval_get_type(files) as ::core::ffi::c_int == IS_ARRAY {
        let mut __ht: *const HashTable = (*files).value.arr;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                pzval = _z;
                let mut file_0: php_imagick_file_t = php_imagick_file_t {
                    type_0: ImagickUndefinedType,
                    absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    absolute_path_len: 0,
                    filename: [0; 4096],
                    filename_len: 0,
                };
                if (zval_get_type(pzval) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    pzval = &raw mut (*(*pzval).value.ref_0).val as *mut zval;
                }
                if !php_imagick_file_init(
                    &raw mut file_0,
                    &raw mut (*(*pzval).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*pzval).value.str_0).len,
                ) {
                    php_imagick_throw_exception(
                        IMAGICK_CLASS,
                        b"Invalid filename provided\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                rc = php_imagick_read_file(intern, &raw mut file_0, ImagickReadImage);
                php_imagick_file_deinit(&raw mut file_0);
                if rc as ::core::ffi::c_uint
                    != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    php_imagick_rw_fail_to_exception(
                        (*intern).magick_wand,
                        rc,
                        &raw mut (*(*pzval).value.str_0).val as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if zval_get_type(files) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(files) as ::core::ffi::c_int == IS_TRUE
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Constructor shouldn't be called with a boolean as the filename\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick___toString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut image_size: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if MagickGetNumberImages((*intern).magick_wand) == 0 as size_t {
        let mut _s: *const ::core::ffi::c_char = b"\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    buffer = MagickGetImageFormat((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        let mut _s_0: *const ::core::ffi::c_char = b"\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        MagickRelinquishMemory(buffer as *mut ::core::ffi::c_void);
        buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    image = MagickGetImageBlob((*intern).magick_wand, &raw mut image_size);
    let mut __z_1: *mut zval = return_value;
    let mut __s_1: *mut zend_string = zend_string_init(
        image as *mut ::core::ffi::c_char,
        image_size,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(image.is_null()) {
        MagickRelinquishMemory(image as *mut ::core::ffi::c_void);
        image = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut mode: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mode,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetNumberImages((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_queryFormats(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut supported_formats: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_ulong = 0;
    let mut pattern: *mut ::core::ffi::c_char = b"*\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut pattern_len: size_t = 1 as size_t;
    let mut num_formats: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    supported_formats = MagickQueryFormats(pattern, &raw mut num_formats);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_ulong;
    while (i as size_t) < num_formats {
        add_next_index_string(return_value, *supported_formats.offset(i as isize));
        if !(*supported_formats.offset(i as isize)).is_null() {
            MagickRelinquishMemory(
                *supported_formats.offset(i as isize) as *mut ::core::ffi::c_void,
            );
            let ref mut fresh0 = *supported_formats.offset(i as isize);
            *fresh0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(supported_formats.is_null()) {
        MagickRelinquishMemory(supported_formats as *mut ::core::ffi::c_void);
        supported_formats = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_queryFonts(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fonts: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_ulong = 0;
    let mut pattern: *mut ::core::ffi::c_char = b"*\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut pattern_len: size_t = 1 as size_t;
    let mut num_fonts: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fonts = MagickQueryFonts(pattern, &raw mut num_fonts);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_ulong;
    while (i as size_t) < num_fonts {
        add_next_index_string(return_value, *fonts.offset(i as isize));
        if !(*fonts.offset(i as isize)).is_null() {
            MagickRelinquishMemory(
                *fonts.offset(i as isize) as *mut ::core::ffi::c_void,
            );
            let ref mut fresh1 = *fonts.offset(i as isize);
            *fresh1 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(fonts.is_null()) {
        MagickRelinquishMemory(fonts as *mut ::core::ffi::c_void);
        fonts = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_queryFontMetrics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut multiline: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut remove_canvas: zend_bool = false;
    let mut query_multiline: zend_bool = false;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut text_len: size_t = 0;
    let mut metrics: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    multiline = ::core::ptr::null_mut::<zval>();
    remove_canvas = 0 as ::core::ffi::c_int != 0;
    query_multiline = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
        &raw mut text,
        &raw mut text_len,
        &raw mut multiline,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(multiline.is_null()) {
        if !strchr(text, '\n' as i32).is_null() {
            query_multiline = 1 as ::core::ffi::c_int != 0;
        }
    } else {
        convert_to_boolean(multiline as *mut zval);
        if zval_get_type(multiline) as ::core::ffi::c_int == IS_TRUE {
            query_multiline = 1 as ::core::ffi::c_int != 0;
        }
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    if MagickGetNumberImages((*intern).magick_wand) < 1 as size_t {
        let mut pixel_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
        let mut status: MagickBooleanType = MagickFalse;
        pixel_wand = NewPixelWand();
        if php_zend_type_core::ptr_is_absent(pixel_wand.is_null()) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to allocate background color for the temporary canvas\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        status = MagickNewImage(
            (*intern).magick_wand,
            1 as size_t,
            1 as size_t,
            pixel_wand,
        );
        pixel_wand = DestroyPixelWand(pixel_wand);
        if status as ::core::ffi::c_uint
            == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to allocate temporary canvas\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        remove_canvas = 1 as ::core::ffi::c_int != 0;
    }
    if query_multiline {
        metrics = MagickQueryMultilineFontMetrics(
            (*intern).magick_wand,
            (*internd).drawing_wand,
            text,
        );
    } else {
        metrics = MagickQueryFontMetrics(
            (*intern).magick_wand,
            (*internd).drawing_wand,
            text,
        );
    }
    if remove_canvas {
        MagickRemoveImage((*intern).magick_wand);
    }
    if php_zend_type_core::ptr_is_absent(metrics.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Failed to query the font metrics\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    } else {
        let mut pbounding: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut bounding: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        pbounding = &raw mut bounding;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_double(
            return_value,
            b"characterWidth\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(0 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"characterHeight\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(1 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"ascender\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(2 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"descender\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(3 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"textWidth\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(4 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"textHeight\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(5 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"maxHorizontalAdvance\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(6 as ::core::ffi::c_int as isize),
        );
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = pbounding;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_double(
            pbounding,
            b"x1\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(7 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            pbounding,
            b"y1\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(8 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            pbounding,
            b"x2\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(9 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            pbounding,
            b"y2\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(10 as ::core::ffi::c_int as isize),
        );
        add_assoc_zval(
            return_value,
            b"boundingBox\0" as *const u8 as *const ::core::ffi::c_char,
            pbounding,
        );
        add_assoc_double(
            return_value,
            b"originX\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(11 as ::core::ffi::c_int as isize),
        );
        add_assoc_double(
            return_value,
            b"originY\0" as *const u8 as *const ::core::ffi::c_char,
            *metrics.offset(12 as ::core::ffi::c_int as isize),
        );
        if php_zend_type_core::ptr_is_present(metrics.is_null()) {
            MagickRelinquishMemory(metrics as *mut ::core::ffi::c_void);
            metrics = ::core::ptr::null_mut::<::core::ffi::c_double>();
        }
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if (*intern).next_out_of_bound {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_current(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __zv: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_readImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut file: php_imagick_file_t = php_imagick_file_t {
        type_0: ImagickUndefinedType,
        absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        absolute_path_len: 0,
        filename: [0; 4096],
        filename_len: 0,
    };
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !php_imagick_file_init(&raw mut file, filename, filename_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = php_imagick_read_file(intern, &raw mut file, ImagickReadImage);
    php_imagick_file_deinit(&raw mut file);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, filename);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_readImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut files: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut files,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __ht: *const HashTable = (*files).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            value = _z;
            let mut file: php_imagick_file_t = php_imagick_file_t {
                type_0: ImagickUndefinedType,
                absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                absolute_path_len: 0,
                filename: [0; 4096],
                filename_len: 0,
            };
            if (zval_get_type(value) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                value = &raw mut (*(*value).value.ref_0).val as *mut zval;
            }
            if !php_imagick_file_init(
                &raw mut file,
                &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*value).value.str_0).len,
            ) {
                php_imagick_throw_exception(
                    IMAGICK_CLASS,
                    b"Invalid filename provided\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            rc = php_imagick_read_file(intern, &raw mut file, ImagickReadImage);
            php_imagick_file_deinit(&raw mut file);
            if rc as ::core::ffi::c_uint
                != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                php_imagick_rw_fail_to_exception(
                    (*intern).magick_wand,
                    rc,
                    &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
                );
                return;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_pingImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut file: php_imagick_file_t = php_imagick_file_t {
        type_0: ImagickUndefinedType,
        absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        absolute_path_len: 0,
        filename: [0; 4096],
        filename_len: 0,
    };
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if !php_imagick_file_init(&raw mut file, filename, filename_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = php_imagick_read_file(intern, &raw mut file, ImagickPingImage);
    php_imagick_file_deinit(&raw mut file);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, filename);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_readImageFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut zstream: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: zend_bool = false;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zstream,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    stream = zend_fetch_resource2_ex(
        zstream,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return;
    }
    result = php_imagick_stream_handler(intern, stream, ImagickReadImageFile);
    if php_zend_type_core::value_is_zero(result as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to read image from the filehandle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        MagickSetImageFilename((*intern).magick_wand, filename);
        MagickSetLastIterator((*intern).magick_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_displayImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut server_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut server_name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut server_name,
        &raw mut server_name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDisplayImage((*intern).magick_wand, server_name);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to display image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_displayImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut server_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut server_name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut server_name,
        &raw mut server_name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDisplayImages((*intern).magick_wand, server_name);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to display images\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_readImageBlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut image_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: ::core::ffi::c_long = 0;
    let mut image_string_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut image_string,
        &raw mut image_string_len,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(image_string_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Zero size image string passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickReadImageBlob(
        (*intern).magick_wand,
        image_string as *const ::core::ffi::c_void,
        image_string_len,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to read image blob\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    MagickSetImageFilename((*intern).magick_wand, filename);
    MagickSetLastIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_blurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to blur image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_waveImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut amplitude: ::core::ffi::c_double = 0.;
    let mut wave_length: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut amplitude,
        &raw mut wave_length,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickWaveImage((*intern).magick_wand, amplitude, wave_length);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to wave image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ClearMagickWand((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_scaleImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut bestfit: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|bb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut bestfit,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !php_imagick_thumbnail_dimensions(
        (*intern).magick_wand,
        bestfit,
        width,
        height,
        &raw mut new_width,
        &raw mut new_height,
        legacy,
    ) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid image geometry\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickScaleImage(
        (*intern).magick_wand,
        new_width as size_t,
        new_height as size_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to scale image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_cropImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickCropImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to crop image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_spreadImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut radius: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSpreadImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to spread image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_swirlImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut degrees: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut degrees,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSwirlImage((*intern).magick_wand, degrees);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to swirl image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_stripImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickStripImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to strip image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_trimImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fuzz,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickTrimImage((*intern).magick_wand, fuzz);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to trim image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_chopImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickChopImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to chop image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clipImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickClipImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to clip image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clipPathImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut clip_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut clip_path_len: size_t = 0;
    let mut inside: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut clip_path,
        &raw mut clip_path_len,
        &raw mut inside,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickClipImagePath(
        (*intern).magick_wand,
        clip_path,
        inside as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to clip path image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_coalesceImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickCoalesceImages((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Coalesce image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_colorFloodfillImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut fill_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut border_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut fill_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut border_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut fill_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut border_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"colorFloodFillImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zdzll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_param,
        &raw mut fuzz,
        &raw mut border_param,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    fill_wand = php_imagick_zval_to_pixelwand(
        fill_param,
        IMAGICK_CLASS,
        &raw mut fill_allocated,
    );
    if php_zend_type_core::ptr_is_absent(fill_wand.is_null()) {
        return;
    }
    border_wand = php_imagick_zval_to_pixelwand(
        border_param,
        IMAGICK_CLASS,
        &raw mut border_allocated,
    );
    if php_zend_type_core::ptr_is_absent(border_wand.is_null()) {
        if fill_allocated {
            fill_wand = DestroyPixelWand(fill_wand);
        }
        return;
    }
    status = MagickColorFloodfillImage(
        (*intern).magick_wand,
        fill_wand,
        fuzz,
        border_wand,
        x as ssize_t,
        y as ssize_t,
    );
    if fill_allocated {
        fill_wand = DestroyPixelWand(fill_wand);
    }
    if border_allocated {
        border_wand = DestroyPixelWand(border_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to color floodfill image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_combineImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickCombineImages((*intern).magick_wand, channel_type as ChannelType);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Combine images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut replace: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    replace = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*replace).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImage((*intern).magick_wand, (*replace).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set the image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickGetImage((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Get image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_addImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_add: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut add_obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut add_obj,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    intern_add = php_imagick_fetch_object((*add_obj).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_add).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAddImage((*intern).magick_wand, (*intern_add).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to add image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    MagickSetLastIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_newImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut format_len: size_t = 0 as size_t;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llz|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
        &raw mut param,
        &raw mut format,
        &raw mut format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickNewImage(
        (*intern).magick_wand,
        columns as size_t,
        rows as size_t,
        color_wand,
    );
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to create new image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(format.is_null()) && php_zend_type_core::value_is_positive(format_len) {
        status = MagickSetImageFormat((*intern).magick_wand, format);
        if status as ::core::ffi::c_uint
            == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to set the image format\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    MagickSetLastIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_newPseudoImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut pseudo_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pseudo_string_len: size_t = 0;
    let mut file: php_imagick_file_t = php_imagick_file_t {
        type_0: ImagickUndefinedType,
        absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        absolute_path_len: 0,
        filename: [0; 4096],
        filename_len: 0,
    };
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
        &raw mut pseudo_string,
        &raw mut pseudo_string_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if imagick_globals.allow_zero_dimension_images as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        if php_zend_type_core::value_is_zero(columns) {
            zend_error(
                E_DEPRECATED,
                b"Creating images with zero columns is deprecated. If you think you need to do this, please open an issue at https://phpimagick.com/issues\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::value_is_zero(rows) {
            zend_error(
                E_DEPRECATED,
                b"Creating images with zero rows is deprecated. If you think you need to do this, please open an issue at https://phpimagick.com/issues\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if strchr(pseudo_string, ':' as i32).is_null() {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid pseudo format string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetSize((*intern).magick_wand, columns as size_t, rows as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to create new pseudo image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !php_imagick_file_init(&raw mut file, pseudo_string, pseudo_string_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = php_imagick_read_file(intern, &raw mut file, ImagickReadImage);
    php_imagick_file_deinit(&raw mut file);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, pseudo_string);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageTotalInkDensity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut ink_density: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    ink_density = MagickGetImageTotalInkDensity((*intern).magick_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = ink_density;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_implodeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickImplodeImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to implode image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_inverseFourierTransformImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_complement: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut complement_obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut magnitude: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ob\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut complement_obj,
        php_imagick_sc_entry,
        &raw mut magnitude,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_complement = php_imagick_fetch_object(
        (*complement_obj).value.obj as *mut zend_object,
    );
    status = MagickInverseFourierTransformImage(
        (*intern).magick_wand,
        (*intern_complement).magick_wand,
        magnitude as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to inversefouriertransformimage image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_levelImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut black_point: ::core::ffi::c_double = 0.;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut white_point: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut black_point,
        &raw mut gamma,
        &raw mut white_point,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickLevelImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        black_point,
        gamma,
        white_point,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to level image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_magnifyImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickMagnifyImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to magnify image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_mapImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_map: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut map_obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dither: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"mapImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ob\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut map_obj,
        php_imagick_sc_entry,
        &raw mut dither,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_map = php_imagick_fetch_object((*map_obj).value.obj as *mut zend_object);
    status = MagickMapImage(
        (*intern).magick_wand,
        (*intern_map).magick_wand,
        dither as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to map image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_matteFloodfillImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"matteFloodfillImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddzll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut alpha,
        &raw mut fuzz,
        &raw mut param,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickMatteFloodfillImage(
        (*intern).magick_wand,
        alpha,
        fuzz,
        color_wand,
        x as ssize_t,
        y as ssize_t,
    );
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to matte floodfill image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_medianFilterImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"medianFilterImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickMedianFilterImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to median filter image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_negateImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut gray: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gray,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickNegateImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        gray as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to negate image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_paintOpaqueImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut target_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fill_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut target_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut fill_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut target_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut fill_allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"paintOpaqueImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zzd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut target_param,
        &raw mut fill_param,
        &raw mut fuzz,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    target_wand = php_imagick_zval_to_pixelwand(
        target_param,
        IMAGICK_CLASS,
        &raw mut target_allocated,
    );
    if php_zend_type_core::ptr_is_absent(target_wand.is_null()) {
        return;
    }
    fill_wand = php_imagick_zval_to_pixelwand(
        fill_param,
        IMAGICK_CLASS,
        &raw mut fill_allocated,
    );
    if php_zend_type_core::ptr_is_absent(fill_wand.is_null()) {
        if target_allocated {
            target_wand = DestroyPixelWand(target_wand);
        }
        return;
    }
    status = MagickPaintOpaqueImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        target_wand,
        fill_wand,
        fuzz,
    );
    if fill_allocated {
        fill_wand = DestroyPixelWand(fill_wand);
    }
    if target_allocated {
        target_wand = DestroyPixelWand(target_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable paint opaque image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_optimizeImageLayers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickOptimizeImageLayers((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Optimize image layers failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_paintTransparentImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut fuzz: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"paintTransparentImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zdd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
        &raw mut alpha,
        &raw mut fuzz,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickPaintTransparentImage((*intern).magick_wand, color_wand, alpha, fuzz);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to paint transparent image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_previewImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut preview: zend_long = 0;
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut preview,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickPreviewImages((*intern).magick_wand, preview as PreviewType);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Preview images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_profileImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut profile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut profile_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut profile,
        &raw mut profile_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickProfileImage(
        (*intern).magick_wand,
        name,
        profile as *const ::core::ffi::c_void,
        profile_len,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to profile image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_quantizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut number_colors: zend_long = 0;
    let mut colorspace: zend_long = 0;
    let mut tree_depth: zend_long = 0;
    let mut dither: zend_bool = false;
    let mut measure_error: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lllbb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut number_colors,
        &raw mut colorspace,
        &raw mut tree_depth,
        &raw mut dither,
        &raw mut measure_error,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickQuantizeImage(
        (*intern).magick_wand,
        number_colors as size_t,
        colorspace as ColorspaceType,
        tree_depth as size_t,
        dither as MagickBooleanType,
        measure_error as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to quantize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_quantizeImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut number_colors: zend_long = 0;
    let mut colorspace: zend_long = 0;
    let mut tree_depth: zend_long = 0;
    let mut dither: zend_bool = false;
    let mut measure_error: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lllbb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut number_colors,
        &raw mut colorspace,
        &raw mut tree_depth,
        &raw mut dither,
        &raw mut measure_error,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickQuantizeImages(
        (*intern).magick_wand,
        number_colors as size_t,
        colorspace as ColorspaceType,
        tree_depth as size_t,
        dither as MagickBooleanType,
        measure_error as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to quantize images\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_reduceNoiseImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"reduceNoiseImage\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickReduceNoiseImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to reduce image noise\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_removeImageProfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut profile: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut name_len: size_t = 0;
    let mut profile_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    profile = MagickRemoveImageProfile(
        (*intern).magick_wand,
        name,
        &raw mut profile_len,
    );
    if php_zend_type_core::ptr_is_absent(profile.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"The image profile does not exist\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char = profile as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(profile.is_null()) {
        MagickRelinquishMemory(profile as *mut ::core::ffi::c_void);
        profile = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_separateImageChannel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSeparateImageChannel((*intern).magick_wand, channel as ChannelType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to separate image channel\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sepiaToneImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut threshold: ::core::ffi::c_double = 0.;
    let mut c_opacity: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut threshold,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    c_opacity = threshold * QuantumRange as ::core::ffi::c_int as ::core::ffi::c_double
        / 100 as ::core::ffi::c_int as ::core::ffi::c_double;
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSepiaToneImage((*intern).magick_wand, c_opacity);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sepia tone image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn s_set_image_bias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut use_quantum: zend_bool,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut bias: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut bias,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if use_quantum {
        bias *= QuantumRange as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    status = MagickSetImageBias((*intern).magick_wand, bias);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image bias\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageBiasQuantum(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    s_set_image_bias(execute_data, return_value, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageBias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    s_set_image_bias(execute_data, return_value, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageBluePrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageBluePrimary((*intern).magick_wand, x, y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image blue primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageBorderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickSetImageBorderColor((*intern).magick_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image border color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageChannelDepth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut depth: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel_type,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageChannelDepth(
        (*intern).magick_wand,
        channel_type as ChannelType,
        depth as size_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image channel depth\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageColormapColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut index: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickSetImageColormapColor(
        (*intern).magick_wand,
        index as size_t,
        color_wand,
    );
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image color map color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageColorspace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut colorspace: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut colorspace,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageColorspace(
        (*intern).magick_wand,
        colorspace as ColorspaceType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image colorspace\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageDispose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut dispose: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dispose,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageDispose((*intern).magick_wand, dispose as DisposeType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image dispose\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageExtent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut rows: zend_long = 0;
    let mut columns: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rows,
        &raw mut columns,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageExtent(
        (*intern).magick_wand,
        rows as size_t,
        columns as size_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image extent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageGreenPrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageGreenPrimary((*intern).magick_wand, x, y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image green primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageInterlaceScheme(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut interlace: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut interlace,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageInterlaceScheme(
        (*intern).magick_wand,
        interlace as InterlaceType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image interlace scheme\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageProfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut profile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut profile_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut profile,
        &raw mut profile_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageProfile(
        (*intern).magick_wand,
        name,
        profile as *const ::core::ffi::c_void,
        profile_len,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image profile\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageRedPrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageRedPrimary((*intern).magick_wand, x, y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image red primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageRenderingIntent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut rendering_intent: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rendering_intent,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageRenderingIntent(
        (*intern).magick_wand,
        rendering_intent as RenderingIntent,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image rendering intent\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageVirtualPixelMethod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut virtual_pixel: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut virtual_pixel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickSetImageVirtualPixelMethod(
        (*intern).magick_wand,
        virtual_pixel as VirtualPixelMethod,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageWhitePoint(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageWhitePoint((*intern).magick_wand, x, y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image white point\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sigmoidalContrastImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut sharpen: zend_bool = false;
    let mut contrast: ::core::ffi::c_double = 0.;
    let mut midpoint: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"bdd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sharpen,
        &raw mut contrast,
        &raw mut midpoint,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSigmoidalContrastImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        sharpen as MagickBooleanType,
        contrast,
        midpoint,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sigmoidal contrast image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_stereoImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object(
        (*magick_object).value.obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickStereoImage((*intern).magick_wand, (*intern_second).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Stereo image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_textureImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object(
        (*magick_object).value.obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickTextureImage((*intern).magick_wand, (*intern_second).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Texture image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_tintImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut tint_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut opacity_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tint_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut opacity_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut tint_allocated: zend_bool = false;
    let mut opacity_allocated: zend_bool = false;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zz|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tint_param,
        &raw mut opacity_param,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tint_wand = php_imagick_zval_to_pixelwand(
        tint_param,
        IMAGICK_CLASS,
        &raw mut tint_allocated,
    );
    if php_zend_type_core::ptr_is_absent(tint_wand.is_null()) {
        return;
    }
    if legacy {
        opacity_wand = php_imagick_zval_to_opacity(
            opacity_param,
            IMAGICK_CLASS,
            &raw mut opacity_allocated,
        );
    } else {
        opacity_wand = php_imagick_zval_to_pixelwand(
            opacity_param,
            IMAGICK_CLASS,
            &raw mut opacity_allocated,
        );
    }
    if php_zend_type_core::ptr_is_absent(opacity_wand.is_null()) {
        if tint_allocated {
            tint_wand = DestroyPixelWand(tint_wand);
        }
        return;
    }
    status = MagickTintImage((*intern).magick_wand, tint_wand, opacity_wand);
    if tint_allocated {
        tint_wand = DestroyPixelWand(tint_wand);
    }
    if opacity_allocated {
        opacity_wand = DestroyPixelWand(opacity_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable tint image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_unsharpMaskImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut amount: ::core::ffi::c_double = 0.;
    let mut threshold: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut amount,
        &raw mut threshold,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickUnsharpMaskImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
        amount,
        threshold,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to unsharp mask image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_convolveImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut kernel_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut kernel: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    let mut order: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut num_elements: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut kernel_array,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    kernel = php_imagick_zval_to_double_array(kernel_array, &raw mut num_elements);
    if php_zend_type_core::ptr_is_absent(kernel.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to read matrix array\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    order = sqrt(num_elements as ::core::ffi::c_double) as ::core::ffi::c_ulong;
    status = MagickConvolveImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        order as size_t,
        kernel,
    );
    _efree(kernel as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to convolve image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_cycleColormapImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut displace: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut displace,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickCycleColormapImage((*intern).magick_wand, displace as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to cycle image colormap\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_deconstructImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickDeconstructImages((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Deconstruct image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageRegion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickGetImageRegion(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Get image region failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_despeckleImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickDespeckleImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to despeckle image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_edgeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEdgeImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to edge image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_embossImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEmbossImage((*intern).magick_wand, radius, sigma);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to emboss image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_enhanceImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEnhanceImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to enhance image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_equalizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEqualizeImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to equalize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_evaluateImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut evaluate_operator: zend_long = 0;
    let mut constant: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ld|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut evaluate_operator,
        &raw mut constant,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickEvaluateImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        evaluate_operator as MagickEvaluateOperator,
        constant,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to evaluate image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_evaluateImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut evaluate_operator: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut evaluated_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut evaluate_operator,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetIteratorIndex((*intern).magick_wand, 0 as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set iterator index\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    evaluated_wand = MagickEvaluateImages(
        (*intern).magick_wand,
        evaluate_operator as MagickEvaluateOperator,
    );
    if php_zend_type_core::ptr_is_absent(evaluated_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Evaluating images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, evaluated_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_forwardFourierTransformImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut magnitude: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magnitude,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickForwardFourierTransformImage(
        (*intern).magick_wand,
        magnitude as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to forwardfouriertransformimage image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageGeometry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut width: ::core::ffi::c_long = 0;
    let mut height: ::core::ffi::c_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    width = MagickGetImageWidth((*intern).magick_wand) as ::core::ffi::c_long;
    height = MagickGetImageHeight((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"width\0" as *const u8 as *const ::core::ffi::c_char,
        width as zend_long,
    );
    add_assoc_long(
        return_value,
        b"height\0" as *const u8 as *const ::core::ffi::c_char,
        height as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"getImageAttribute\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    attribute = MagickGetImageAttribute((*intern).magick_wand, key);
    if php_zend_type_core::ptr_is_absent(attribute.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = attribute;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(attribute.is_null()) {
        MagickRelinquishMemory(attribute as *mut ::core::ffi::c_void);
        attribute = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageBackgroundColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tmp_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = NewPixelWand();
    status = MagickGetImageBackgroundColor((*intern).magick_wand, tmp_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image background color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp_wand = DestroyPixelWand(tmp_wand);
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image background color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageBluePrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageBluePrimary((*intern).magick_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image blue primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(return_value, b"x\0" as *const u8 as *const ::core::ffi::c_char, x);
    add_assoc_double(return_value, b"y\0" as *const u8 as *const ::core::ffi::c_char, y);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageBorderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tmp_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = NewPixelWand();
    status = MagickGetImageBorderColor((*intern).magick_wand, tmp_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image border color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp_wand = DestroyPixelWand(tmp_wand);
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image border color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelDepth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut channel_depth: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    channel_depth = MagickGetImageChannelDepth(
        (*intern).magick_wand,
        channel_type as ChannelType,
    ) as zend_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = channel_depth;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelDistortion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut metric_type: zend_long = 0;
    let mut distortion: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut channel_type,
        &raw mut metric_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageChannelDistortion(
        (*intern).magick_wand,
        (*intern_second).magick_wand,
        channel_type as ChannelType,
        metric_type as MetricType,
        &raw mut distortion,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image channel distortion\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = distortion;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelExtrema(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut minima: size_t = 0;
    let mut maxima: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"getImageChannelExtrema\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageChannelExtrema(
        (*intern).magick_wand,
        channel_type as ChannelType,
        &raw mut minima,
        &raw mut maxima,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image channel extrema\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"minima\0" as *const u8 as *const ::core::ffi::c_char,
        minima as zend_long,
    );
    add_assoc_long(
        return_value,
        b"maxima\0" as *const u8 as *const ::core::ffi::c_char,
        maxima as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelMean(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut mean: ::core::ffi::c_double = 0.;
    let mut standard_deviation: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageChannelMean(
        (*intern).magick_wand,
        channel_type as ChannelType,
        &raw mut mean,
        &raw mut standard_deviation,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image channel mean\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(
        return_value,
        b"mean\0" as *const u8 as *const ::core::ffi::c_char,
        mean,
    );
    add_assoc_double(
        return_value,
        b"standardDeviation\0" as *const u8 as *const ::core::ffi::c_char,
        standard_deviation,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageChannelStatistics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let channels: [::core::ffi::c_long; 10] = [
        UndefinedChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        RedChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        CyanChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        GreenChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        MagentaChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        BlueChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        YellowChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        OpacityChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        BlackChannel as ::core::ffi::c_int as ::core::ffi::c_long,
        MatteChannel as ::core::ffi::c_int as ::core::ffi::c_long,
    ];
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut statistics: *mut ChannelStatistics = ::core::ptr::null_mut::<
        ChannelStatistics,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut elements: ::core::ffi::c_uint = 10 as ::core::ffi::c_uint;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    statistics = MagickGetImageChannelStatistics((*intern).magick_wand);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while i < elements {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut tmp;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_double(
            &raw mut tmp,
            b"mean\0" as *const u8 as *const ::core::ffi::c_char,
            (*statistics.offset(channels[i as usize] as isize)).mean,
        );
        add_assoc_double(
            &raw mut tmp,
            b"minima\0" as *const u8 as *const ::core::ffi::c_char,
            (*statistics.offset(channels[i as usize] as isize)).minima,
        );
        add_assoc_double(
            &raw mut tmp,
            b"maxima\0" as *const u8 as *const ::core::ffi::c_char,
            (*statistics.offset(channels[i as usize] as isize)).maxima,
        );
        add_assoc_double(
            &raw mut tmp,
            b"standardDeviation\0" as *const u8 as *const ::core::ffi::c_char,
            (*statistics.offset(channels[i as usize] as isize)).standard_deviation,
        );
        add_assoc_long(
            &raw mut tmp,
            b"depth\0" as *const u8 as *const ::core::ffi::c_char,
            (*statistics.offset(channels[i as usize] as isize)).depth as zend_long,
        );
        add_index_zval(return_value, channels[i as usize] as zend_ulong, &raw mut tmp);
        i = i.wrapping_add(1);
    }
    MagickRelinquishMemory(statistics as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageColormapColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tmp_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut index: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = NewPixelWand();
    status = MagickGetImageColormapColor(
        (*intern).magick_wand,
        index as size_t,
        tmp_wand,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image colormap color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp_wand = DestroyPixelWand(tmp_wand);
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image colormap color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageColorspace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut colorSpace: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    colorSpace = MagickGetImageColorspace((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = colorSpace as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageCompose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut composite: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    composite = MagickGetImageCompose((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = composite as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageDelay(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut delay: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    delay = MagickGetImageDelay((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = delay as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageDepth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut depth: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    depth = MagickGetImageDepth((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = depth as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageDistortion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut metric_type: zend_long = 0;
    let mut distortion: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut metric_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageDistortion(
        (*intern).magick_wand,
        (*intern_second).magick_wand,
        metric_type as MetricType,
        &raw mut distortion,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image distortion\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = distortion;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageExtrema(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut min: size_t = 0;
    let mut max: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"getImageExtrema\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageExtrema((*intern).magick_wand, &raw mut min, &raw mut max);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image extrema\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"min\0" as *const u8 as *const ::core::ffi::c_char,
        min as zend_long,
    );
    add_assoc_long(
        return_value,
        b"max\0" as *const u8 as *const ::core::ffi::c_char,
        max as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageDispose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut dispose: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    dispose = MagickGetImageDispose((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = dispose as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageGamma(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut gamma: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    gamma = MagickGetImageGamma((*intern).magick_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = gamma;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageGreenPrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageGreenPrimary((*intern).magick_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image green primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(return_value, b"x\0" as *const u8 as *const ::core::ffi::c_char, x);
    add_assoc_double(return_value, b"y\0" as *const u8 as *const ::core::ffi::c_char, y);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageHeight(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut height: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    height = MagickGetImageHeight((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = height as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageHistogram(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut colors: size_t = 0 as size_t;
    let mut i: ::core::ffi::c_ulong = 0;
    let mut tmp_pixelwand: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    wand_array = MagickGetImageHistogram((*intern).magick_wand, &raw mut colors);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_ulong;
    while (i as size_t) < colors {
        if !(*wand_array.offset(i as isize)).is_null() {
            object_init_ex(&raw mut tmp_pixelwand, php_imagickpixel_sc_entry);
            internp = php_imagickpixel_fetch_object(
                tmp_pixelwand.value.obj as *mut zend_object,
            );
            php_imagick_replace_pixelwand(internp, *wand_array.offset(i as isize));
            add_next_index_zval(return_value, &raw mut tmp_pixelwand);
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(wand_array.is_null()) {
        MagickRelinquishMemory(wand_array as *mut ::core::ffi::c_void);
        wand_array = ::core::ptr::null_mut::<*mut PixelWand>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageInterlaceScheme(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut interlace: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    interlace = MagickGetImageInterlaceScheme((*intern).magick_wand)
        as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = interlace as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageIterations(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut iterations: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    iterations = MagickGetImageIterations((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = iterations as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageMatteColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tmp_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = NewPixelWand();
    status = MagickGetImageMatteColor((*intern).magick_wand, tmp_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image matte color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp_wand = DestroyPixelWand(tmp_wand);
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable get image matter color\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImagePage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: size_t = 0;
    let mut height: size_t = 0;
    let mut x: ssize_t = 0;
    let mut y: ssize_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImagePage(
        (*intern).magick_wand,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image page\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"width\0" as *const u8 as *const ::core::ffi::c_char,
        width as zend_long,
    );
    add_assoc_long(
        return_value,
        b"height\0" as *const u8 as *const ::core::ffi::c_char,
        height as zend_long,
    );
    add_assoc_long(
        return_value,
        b"x\0" as *const u8 as *const ::core::ffi::c_char,
        x as zend_long,
    );
    add_assoc_long(
        return_value,
        b"y\0" as *const u8 as *const ::core::ffi::c_char,
        y as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImagePixelColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut tmp_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = NewPixelWand();
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Failed to allocate new PixelWand\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickGetImagePixelColor(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        tmp_wand,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmp_wand = DestroyPixelWand(tmp_wand);
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable get image pixel color\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageProfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut profile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut length: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    profile = MagickGetImageProfile((*intern).magick_wand, name, &raw mut length)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(profile.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            profile,
            length,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(profile.is_null()) {
            MagickRelinquishMemory(profile as *mut ::core::ffi::c_void);
            profile = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return;
    }
    php_imagick_throw_exception(
        IMAGICK_CLASS,
        b"Can not get image profile\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageRedPrimary(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageRedPrimary((*intern).magick_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image red primary\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(return_value, b"x\0" as *const u8 as *const ::core::ffi::c_char, x);
    add_assoc_double(return_value, b"y\0" as *const u8 as *const ::core::ffi::c_char, y);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageRenderingIntent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut renderingIntent: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    renderingIntent = MagickGetImageRenderingIntent((*intern).magick_wand)
        as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = renderingIntent as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageResolution((*intern).magick_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image resolution\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(return_value, b"x\0" as *const u8 as *const ::core::ffi::c_char, x);
    add_assoc_double(return_value, b"y\0" as *const u8 as *const ::core::ffi::c_char, y);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageScene(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut scene: ::core::ffi::c_ulong = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    scene = MagickGetImageScene((*intern).magick_wand) as ::core::ffi::c_ulong;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = scene as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageSignature(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut signature: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    signature = MagickGetImageSignature((*intern).magick_wand);
    let mut _s: *const ::core::ffi::c_char = signature;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(signature.is_null()) {
        MagickRelinquishMemory(signature as *mut ::core::ffi::c_void);
        signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageTicksPerSecond(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut ticks: ::core::ffi::c_ulong = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    ticks = MagickGetImageTicksPerSecond((*intern).magick_wand) as ::core::ffi::c_ulong;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ticks as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut imageType: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    imageType = MagickGetImageType((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = imageType as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageUnits(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut resolutionType: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    resolutionType = MagickGetImageUnits((*intern).magick_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = resolutionType as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageVirtualPixelMethod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut pixelMethod: ::core::ffi::c_long = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixelMethod = MagickGetImageVirtualPixelMethod((*intern).magick_wand)
        as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = pixelMethod as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageWhitePoint(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGetImageWhitePoint((*intern).magick_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get image white point\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_double(return_value, b"x\0" as *const u8 as *const ::core::ffi::c_char, x);
    add_assoc_double(return_value, b"y\0" as *const u8 as *const ::core::ffi::c_char, y);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageWidth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut width: ::core::ffi::c_ulong = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    width = MagickGetImageWidth((*intern).magick_wand) as ::core::ffi::c_ulong;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = width as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getNumberImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut num_images: ::core::ffi::c_ulong = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    num_images = MagickGetNumberImages((*intern).magick_wand) as ::core::ffi::c_ulong;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = num_images as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn s_resize_bounding_box(
    mut magick_wand: *mut MagickWand,
    mut box_width: zend_long,
    mut box_height: zend_long,
    mut fill: zend_bool,
    mut legacy: zend_bool,
) -> zend_bool {
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut extent_x: zend_long = 0;
    let mut extent_y: zend_long = 0;
    if !php_imagick_thumbnail_dimensions(
        magick_wand,
        1 as ::core::ffi::c_int != 0,
        box_width,
        box_height,
        &raw mut new_width,
        &raw mut new_height,
        legacy,
    ) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if MagickThumbnailImage(magick_wand, new_width as size_t, new_height as size_t)
        as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if !fill {
        return 1 as ::core::ffi::c_int != 0;
    }
    extent_x = if box_width > new_width {
        (box_width - new_width) / 2 as zend_long
    } else {
        0 as zend_long
    };
    extent_y = if box_height > new_height {
        (box_height - new_height) / 2 as zend_long
    } else {
        0 as zend_long
    };
    if MagickExtentImage(
        magick_wand,
        box_width as size_t,
        box_height as size_t,
        extent_x as ssize_t * -(1 as ::core::ffi::c_int) as ssize_t,
        extent_y as ssize_t * -(1 as ::core::ffi::c_int) as ssize_t,
    ) as ::core::ffi::c_uint == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_thumbnailImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut width: zend_long = 0 as zend_long;
    let mut height: zend_long = 0 as zend_long;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut bestfit: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut fill: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut width_is_null: bool = 0 as ::core::ffi::c_int != 0;
    let mut height_is_null: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l!l!|bbb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut width_is_null,
        &raw mut height,
        &raw mut height_is_null,
        &raw mut bestfit,
        &raw mut fill,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero(bestfit as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(fill as ::core::ffi::c_int) {
        if !s_resize_bounding_box((*intern).magick_wand, width, height, fill, legacy) {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to resize and fill image\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        if !php_imagick_thumbnail_dimensions(
            (*intern).magick_wand,
            bestfit,
            width,
            height,
            &raw mut new_width,
            &raw mut new_height,
            legacy,
        ) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Invalid image geometry\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if MagickThumbnailImage(
            (*intern).magick_wand,
            new_width as size_t,
            new_height as size_t,
        ) as ::core::ffi::c_uint
            == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_convert_imagick_exception(
                (*intern).magick_wand,
                b"Unable to thumbnail image\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[inline]
unsafe extern "C" fn im_round_helper_class(
    mut value: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    if value >= 0.0f64 {
        return floor(value + 0.5f64)
    } else {
        return ceil(value - 0.5f64)
    };
}
unsafe extern "C" fn s_calculate_crop(
    mut orig_width: zend_long,
    mut orig_height: zend_long,
    mut desired_width: zend_long,
    mut desired_height: zend_long,
    mut new_width: *mut zend_long,
    mut new_height: *mut zend_long,
    mut offset_x: *mut zend_long,
    mut offset_y: *mut zend_long,
    mut legacy: zend_bool,
) {
    let mut ratio_x: ::core::ffi::c_double = 0.;
    let mut ratio_y: ::core::ffi::c_double = 0.;
    let mut temp_new_width: ::core::ffi::c_long = 0;
    let mut temp_new_height: ::core::ffi::c_long = 0;
    ratio_x = desired_width as ::core::ffi::c_double
        / orig_width as ::core::ffi::c_double;
    ratio_y = desired_height as ::core::ffi::c_double
        / orig_height as ::core::ffi::c_double;
    if ratio_x > ratio_y {
        temp_new_width = desired_width as ::core::ffi::c_long;
        if legacy {
            temp_new_height = (ratio_x * orig_height as ::core::ffi::c_double)
                as ::core::ffi::c_long;
        } else {
            temp_new_height = im_round_helper_class(
                ratio_x * orig_height as ::core::ffi::c_double,
            ) as ::core::ffi::c_long;
        }
    } else {
        temp_new_height = desired_height as ::core::ffi::c_long;
        if legacy {
            temp_new_width = (ratio_y * orig_width as ::core::ffi::c_double)
                as ::core::ffi::c_long;
        } else {
            temp_new_width = im_round_helper_class(
                ratio_y * orig_width as ::core::ffi::c_double,
            ) as ::core::ffi::c_long;
        }
    }
    *new_width = temp_new_width as zend_long;
    *new_height = temp_new_height as zend_long;
    *offset_x = ((temp_new_width as zend_long - desired_width) / 2 as zend_long)
        as ::core::ffi::c_long as zend_long;
    *offset_y = ((temp_new_height as zend_long - desired_height) / 2 as zend_long)
        as ::core::ffi::c_long as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_calculateCrop(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut orig_width: zend_long = 0;
    let mut orig_height: zend_long = 0;
    let mut desired_width: zend_long = 0;
    let mut desired_height: zend_long = 0;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut offset_x: zend_long = 0;
    let mut offset_y: zend_long = 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut orig_width,
        &raw mut orig_height,
        &raw mut desired_width,
        &raw mut desired_height,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_nonpositive(orig_width) || php_zend_type_core::value_is_nonpositive(orig_height)
        || php_zend_type_core::value_is_nonpositive(desired_width) || php_zend_type_core::value_is_nonpositive(desired_height)
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"All values must be above zero.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    s_calculate_crop(
        orig_width,
        orig_height,
        desired_width,
        desired_height,
        &raw mut new_width,
        &raw mut new_height,
        &raw mut offset_x,
        &raw mut offset_y,
        legacy,
    );
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"width\0" as *const u8 as *const ::core::ffi::c_char,
        new_width,
    );
    add_assoc_long(
        return_value,
        b"height\0" as *const u8 as *const ::core::ffi::c_char,
        new_height,
    );
    add_assoc_long(
        return_value,
        b"offset_x\0" as *const u8 as *const ::core::ffi::c_char,
        offset_x,
    );
    add_assoc_long(
        return_value,
        b"offset_y\0" as *const u8 as *const ::core::ffi::c_char,
        offset_y,
    );
}
unsafe extern "C" fn s_crop_thumbnail_image(
    mut magick_wand: *mut MagickWand,
    mut desired_width: zend_long,
    mut desired_height: zend_long,
    mut legacy: zend_bool,
) -> zend_bool {
    let mut offset_x: zend_long = 0 as zend_long;
    let mut offset_y: zend_long = 0 as zend_long;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut orig_width: zend_long = MagickGetImageWidth(magick_wand) as zend_long;
    let mut orig_height: zend_long = MagickGetImageHeight(magick_wand) as zend_long;
    if orig_width == desired_width && orig_height == desired_height {
        if php_zend_type_core::value_is_zero(MagickStripImage(magick_wand) as u64) {
            return 0 as ::core::ffi::c_int != 0;
        }
        return 1 as ::core::ffi::c_int != 0;
    }
    s_calculate_crop(
        orig_width,
        orig_height,
        desired_width,
        desired_height,
        &raw mut new_width,
        &raw mut new_height,
        &raw mut offset_x,
        &raw mut offset_y,
        legacy,
    );
    if MagickThumbnailImage(magick_wand, new_width as size_t, new_height as size_t)
        as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if new_width == desired_width && new_height == desired_height {
        return 1 as ::core::ffi::c_int != 0;
    }
    if MagickCropImage(
        magick_wand,
        desired_width as size_t,
        desired_height as size_t,
        offset_x as ssize_t,
        offset_y as ssize_t,
    ) as ::core::ffi::c_uint == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    MagickSetImagePage(
        magick_wand,
        desired_width as size_t,
        desired_height as size_t,
        0 as ssize_t,
        0 as ssize_t,
    );
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_cropThumbnailImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut crop_width: zend_long = 0;
    let mut crop_height: zend_long = 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut crop_width,
        &raw mut crop_height,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !s_crop_thumbnail_image((*intern).magick_wand, crop_width, crop_height, legacy) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to crop-thumbnail image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_resetIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    MagickResetIterator((*intern).magick_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    MagickSetFirstIterator((*intern).magick_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setFirstIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    MagickSetFirstIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setLastIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    MagickSetLastIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_previousImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickPreviousImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickNextImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*intern).next_out_of_bound = 1 as ::core::ffi::c_int != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_nextImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickNextImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*intern).next_out_of_bound = 1 as ::core::ffi::c_int != 0;
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_hasPreviousImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickHasPreviousImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_hasNextImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickHasNextImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickGetImageIndex((*intern).magick_wand) as MagickBooleanType;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = status as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut index: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetIteratorIndex((*intern).magick_wand, index as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image index\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_removeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRemoveImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to remove image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*intern).next_out_of_bound = 0 as ::core::ffi::c_int != 0;
    MagickSetLastIterator((*intern).magick_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageFilename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    filename = MagickGetImageFilename((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return;
    }
    let mut _s: *const ::core::ffi::c_char = filename;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        MagickRelinquishMemory(filename as *mut ::core::ffi::c_void);
        filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageSize((*intern).magick_wand) as ::core::ffi::c_long
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn s_image_has_format(mut magick_wand: *mut MagickWand) -> zend_bool {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: zend_bool = false;
    buffer = MagickGetImageFormat(magick_wand);
    ret = php_zend_type_core::ptr_is_present(buffer.is_null()) && *buffer as ::core::ffi::c_int != '\0' as i32;
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        MagickRelinquishMemory(buffer as *mut ::core::ffi::c_void);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageBlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image_contents: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut image_size: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !s_image_has_format((*intern).magick_wand) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Image has no format\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    image_contents = MagickGetImageBlob((*intern).magick_wand, &raw mut image_size);
    if php_zend_type_core::ptr_is_absent(image_contents.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to get the image contents (empty or invalid image?)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        image_contents as *mut ::core::ffi::c_char,
        image_size,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(image_contents.is_null()) {
        MagickRelinquishMemory(image_contents as *mut ::core::ffi::c_void);
        image_contents = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImagesBlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image_contents: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut image_size: size_t = 0;
    let mut current: ::core::ffi::c_int = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    current = MagickGetIteratorIndex((*intern).magick_wand) as ::core::ffi::c_int;
    MagickResetIterator((*intern).magick_wand);
    while php_zend_type_core::value_is_nonzero(MagickNextImage((*intern).magick_wand) as u64) {
        if !s_image_has_format((*intern).magick_wand) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Image has no format\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    status = MagickSetIteratorIndex((*intern).magick_wand, current as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set the iterator index\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    image_contents = MagickGetImagesBlob((*intern).magick_wand, &raw mut image_size);
    if php_zend_type_core::ptr_is_absent(image_contents.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to get the image contents (empty or invalid image?)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        image_contents as *mut ::core::ffi::c_char,
        image_size,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(image_contents.is_null()) {
        MagickRelinquishMemory(image_contents as *mut ::core::ffi::c_void);
        image_contents = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !s_image_has_format((*intern).magick_wand) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Image has no format\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    format = MagickGetImageFormat((*intern).magick_wand);
    let mut _s: *const ::core::ffi::c_char = format;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        MagickRelinquishMemory(format as *mut ::core::ffi::c_void);
        format = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageMimeType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mime_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !s_image_has_format((*intern).magick_wand) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Image has no format\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    format = MagickGetImageFormat((*intern).magick_wand);
    mime_type = MagickToMime(format);
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        MagickRelinquishMemory(format as *mut ::core::ffi::c_void);
        format = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_absent(mime_type.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to get image mime-type\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char = mime_type;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(mime_type.is_null()) {
        MagickRelinquishMemory(mime_type as *mut ::core::ffi::c_void);
        mime_type = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn s_add_assoc_str(
    mut array: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
) {
    add_assoc_string(
        array,
        key,
        (if php_zend_type_core::ptr_is_present(value.is_null()) {
            value
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        }) as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn s_add_named_strings(
    mut array: *mut zval,
    mut haystack: *const ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut found: ::core::ffi::c_uint = 0;
    let mut last_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut num_keys: size_t = 0;
    let mut trim: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut line_string: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut str_keys: [*const ::core::ffi::c_char; 6] = [
        b"Format: \0" as *const u8 as *const ::core::ffi::c_char,
        b"Units: \0" as *const u8 as *const ::core::ffi::c_char,
        b"Type: \0" as *const u8 as *const ::core::ffi::c_char,
        b"Colorspace: \0" as *const u8 as *const ::core::ffi::c_char,
        b"Filesize: \0" as *const u8 as *const ::core::ffi::c_char,
        b"Compression: \0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut arr_keys: [*const ::core::ffi::c_char; 6] = [
        b"format\0" as *const u8 as *const ::core::ffi::c_char,
        b"units\0" as *const u8 as *const ::core::ffi::c_char,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        b"colorSpace\0" as *const u8 as *const ::core::ffi::c_char,
        b"fileSize\0" as *const u8 as *const ::core::ffi::c_char,
        b"compression\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    found = 0 as ::core::ffi::c_uint;
    buffer = _estrdup(haystack);
    num_keys = (::core::mem::size_of::<[*const ::core::ffi::c_char; 6]>() as usize)
        .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
        as size_t;
    line = strtok_r(
        buffer,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut last_ptr,
    );
    while (found as size_t) < num_keys && php_zend_type_core::ptr_is_present(line.is_null()) {
        line_string = zend_string_init(line, strlen(line), 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        trim = php_trim(
            line_string,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            3 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_present(trim.is_null()) {
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < num_keys {
                if strncmp(
                    &raw mut (*trim).val as *mut ::core::ffi::c_char,
                    str_keys[i as usize],
                    strlen(str_keys[i as usize]),
                ) == 0 as ::core::ffi::c_int
                {
                    add_assoc_string(
                        array,
                        arr_keys[i as usize],
                        (&raw mut (*trim).val as *mut ::core::ffi::c_char)
                            .offset(strlen(str_keys[i as usize]) as isize),
                    );
                    found = found.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        zend_string_release(line_string as *mut zend_string);
        zend_string_release(trim as *mut zend_string);
        line = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut last_ptr,
        );
    }
    _efree(buffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_identifyImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut identify: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut signature: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut append_raw_string: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut array: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pArray: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut append_raw_string,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    identify = MagickIdentifyImage((*intern).magick_wand);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    filename = MagickGetImageFilename((*intern).magick_wand);
    s_add_assoc_str(
        return_value,
        b"imageName\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        MagickRelinquishMemory(filename as *mut ::core::ffi::c_void);
        filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    format = MagickGetImageFormat((*intern).magick_wand);
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        let mut mime_type: *mut ::core::ffi::c_char = MagickToMime(format);
        if php_zend_type_core::ptr_is_present(mime_type.is_null()) {
            s_add_assoc_str(
                return_value,
                b"mimetype\0" as *const u8 as *const ::core::ffi::c_char,
                mime_type,
            );
            if php_zend_type_core::ptr_is_present(mime_type.is_null()) {
                MagickRelinquishMemory(mime_type as *mut ::core::ffi::c_void);
                mime_type = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        } else {
            s_add_assoc_str(
                return_value,
                b"mimetype\0" as *const u8 as *const ::core::ffi::c_char,
                b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(format.is_null()) {
            MagickRelinquishMemory(format as *mut ::core::ffi::c_void);
            format = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    } else {
        s_add_assoc_str(
            return_value,
            b"mimetype\0" as *const u8 as *const ::core::ffi::c_char,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    s_add_named_strings(return_value, identify);
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut array;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    pArray = &raw mut array;
    add_assoc_long(
        pArray,
        b"width\0" as *const u8 as *const ::core::ffi::c_char,
        MagickGetImageWidth((*intern).magick_wand) as zend_long,
    );
    add_assoc_long(
        pArray,
        b"height\0" as *const u8 as *const ::core::ffi::c_char,
        MagickGetImageHeight((*intern).magick_wand) as zend_long,
    );
    add_assoc_zval(
        return_value,
        b"geometry\0" as *const u8 as *const ::core::ffi::c_char,
        pArray,
    );
    if MagickGetImageResolution((*intern).magick_wand, &raw mut x, &raw mut y)
        as ::core::ffi::c_uint == MagickTrue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut geometry_array: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = &raw mut geometry_array;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_double(
            &raw mut geometry_array,
            b"x\0" as *const u8 as *const ::core::ffi::c_char,
            x,
        );
        add_assoc_double(
            &raw mut geometry_array,
            b"y\0" as *const u8 as *const ::core::ffi::c_char,
            y,
        );
        add_assoc_zval(
            return_value,
            b"resolution\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut geometry_array,
        );
    }
    signature = MagickGetImageSignature((*intern).magick_wand);
    s_add_assoc_str(
        return_value,
        b"signature\0" as *const u8 as *const ::core::ffi::c_char,
        signature,
    );
    if php_zend_type_core::ptr_is_present(signature.is_null()) {
        MagickRelinquishMemory(signature as *mut ::core::ffi::c_void);
        signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_one(append_raw_string as ::core::ffi::c_int) {
        add_assoc_string(
            return_value,
            b"rawOutput\0" as *const u8 as *const ::core::ffi::c_char,
            identify,
        );
    }
    if php_zend_type_core::ptr_is_present(identify.is_null()) {
        MagickRelinquishMemory(identify as *mut ::core::ffi::c_void);
        identify = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageColors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageColors((*intern).magick_wand)
        as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_commentImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut comment: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut comment_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut comment,
        &raw mut comment_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickCommentImage((*intern).magick_wand, comment);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to comment image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageFilename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageFilename((*intern).magick_wand, filename);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image filename\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut attribute_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"setImageAttribute\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut attribute,
        &raw mut attribute_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageAttribute((*intern).magick_wand, key, attribute);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image attribute\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageBackgroundColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickSetImageBackgroundColor((*intern).magick_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image background color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageCompose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut compose: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut compose,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageCompose((*intern).magick_wand, compose as CompositeOperator);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image composite operator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageCompression(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageCompression((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageCompression(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut compression: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut compression,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageCompression(
        (*intern).magick_wand,
        compression as CompressionType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageDelay(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut delay: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut delay,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageDelay((*intern).magick_wand, delay as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image delay\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_colorizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut color_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut opacity_param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut opacity_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut color_allocated: zend_bool = false;
    let mut opacity_allocated: zend_bool = false;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zz|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut color_param,
        &raw mut opacity_param,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(
        color_param,
        IMAGICK_CLASS,
        &raw mut color_allocated,
    );
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    if legacy {
        opacity_wand = php_imagick_zval_to_opacity(
            opacity_param,
            IMAGICK_CLASS,
            &raw mut opacity_allocated,
        );
    } else {
        opacity_wand = php_imagick_zval_to_pixelwand(
            opacity_param,
            IMAGICK_CLASS,
            &raw mut opacity_allocated,
        );
    }
    if php_zend_type_core::ptr_is_absent(opacity_wand.is_null()) {
        if color_allocated {
            color_wand = DestroyPixelWand(color_wand);
        }
        return;
    }
    if legacy {
        param_wand = php_imagick_clone_pixelwand(color_wand);
        if php_zend_type_core::ptr_is_absent(param_wand.is_null()) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"Failed to allocate\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        PixelSetOpacity(param_wand, PixelGetOpacity(opacity_wand));
        PixelSetAlpha(param_wand, PixelGetAlpha(opacity_wand));
        status = MagickColorizeImage((*intern).magick_wand, param_wand, param_wand);
        param_wand = DestroyPixelWand(param_wand);
    } else {
        status = MagickColorizeImage((*intern).magick_wand, color_wand, opacity_wand);
    }
    if color_allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if opacity_allocated {
        opacity_wand = DestroyPixelWand(opacity_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to colorize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_compareImageChannels(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel_type: zend_long = 0;
    let mut metric_type: zend_long = 0;
    let mut distortion: ::core::ffi::c_double = 0.;
    let mut new_wand: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pNewWand: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut channel_type,
        &raw mut metric_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickCompareImageChannels(
        (*intern).magick_wand,
        (*intern_second).magick_wand,
        channel_type as ChannelType,
        metric_type as MetricType,
        &raw mut distortion,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Compare image channels failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    pNewWand = &raw mut new_wand;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    object_init_ex(pNewWand, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object((*pNewWand).value.obj as *mut zend_object);
    php_imagick_replace_magickwand(intern_return, tmp_wand);
    add_next_index_zval(return_value, pNewWand);
    add_next_index_double(return_value, distortion);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_compareImageLayers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut compare_method: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut compare_method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickCompareImageLayers(
        (*intern).magick_wand,
        compare_method as ImageLayerMethod,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Compare image layers failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_flattenImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickSetFirstIterator((*intern).magick_wand);
    tmp_wand = MagickFlattenImages((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Flatten images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_flipImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickFlipImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to flip image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_flopImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickFlopImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to flop image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_frameImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut inner_bevel: zend_long = 0;
    let mut outer_bevel: zend_long = 0;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zllll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
        &raw mut width,
        &raw mut height,
        &raw mut inner_bevel,
        &raw mut outer_bevel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickFrameImage(
        (*intern).magick_wand,
        color_wand,
        width as size_t,
        height as size_t,
        inner_bevel as ssize_t,
        outer_bevel as ssize_t,
    );
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to frame image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_fxImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut expression: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut expression_len: size_t = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut expression,
        &raw mut expression_len,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickFxImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        expression,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Fx image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_gammaImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gamma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGammaImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        gamma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to gamma image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_gaussianBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickGaussianBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to gaussian blur image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_compareImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut metric_type: zend_long = 0;
    let mut distortion: ::core::ffi::c_double = 0.;
    let mut new_wand: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pNewWand: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut metric_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pNewWand = &raw mut new_wand;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    tmp_wand = MagickCompareImages(
        (*intern).magick_wand,
        (*intern_second).magick_wand,
        metric_type as MetricType,
        &raw mut distortion,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Compare images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(pNewWand, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object((*pNewWand).value.obj as *mut zend_object);
    php_imagick_replace_magickwand(intern_return, tmp_wand);
    add_next_index_zval(return_value, pNewWand);
    add_next_index_double(return_value, distortion);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_contrastImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut contrast: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut contrast,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickContrastImage((*intern).magick_wand, contrast as MagickBooleanType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to contrast image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageDepth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut depth: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut depth,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageDepth((*intern).magick_wand, depth as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image depth\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageGamma(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut gamma,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageGamma((*intern).magick_wand, gamma);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image gamma\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageIterations(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut iterations: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut iterations,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageIterations((*intern).magick_wand, iterations as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image iterations\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageMatteColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickSetImageMatteColor((*intern).magick_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image matte color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImagePage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImagePage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image page\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x_res: ::core::ffi::c_double = 0.;
    let mut y_res: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x_res,
        &raw mut y_res,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageResolution((*intern).magick_wand, x_res, y_res);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image resolution\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageScene(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut scene: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut scene,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageScene((*intern).magick_wand, scene as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image scene\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageTicksPerSecond(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut ticks_per_second: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ticks_per_second,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageTicksPerSecond(
        (*intern).magick_wand,
        ticks_per_second as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image ticks per second\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image_type: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut image_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageType((*intern).magick_wand, image_type as ImageType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image type\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageUnits(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut units: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut units,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageUnits((*intern).magick_wand, units as ResolutionType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image units\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut format_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut format,
        &raw mut format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageFormat((*intern).magick_wand, format);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image format\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_charcoalImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickCharcoalImage((*intern).magick_wand, sigma, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to charcoal image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_oilPaintImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickOilPaintImage((*intern).magick_wand, radius);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to oilpaint image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_normalizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickNormalizeImageChannel((*intern).magick_wand, channel as ChannelType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to normalize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_labelImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut label: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut label_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut label,
        &raw mut label_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickLabelImage((*intern).magick_wand, label);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to label image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_writeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0 as size_t;
    let mut free_filename: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut file: php_imagick_file_t = php_imagick_file_t {
        type_0: ImagickUndefinedType,
        absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        absolute_path_len: 0,
        filename: [0; 4096],
        filename_len: 0,
    };
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        filename = MagickGetImageFilename((*intern).magick_wand);
        if php_zend_type_core::ptr_is_absent(filename.is_null()) {
            php_imagick_throw_exception(
                IMAGICK_CLASS,
                b"No image filename specified\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        filename_len = strlen(filename);
        free_filename = 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_zero(filename_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Can not use empty string as a filename\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !php_imagick_file_init(&raw mut file, filename, filename_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = php_imagick_write_file(
        intern,
        &raw mut file,
        ImagickWriteImage,
        0 as ::core::ffi::c_int != 0,
    );
    php_imagick_file_deinit(&raw mut file);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, filename);
        if free_filename {
            if php_zend_type_core::ptr_is_present(filename.is_null()) {
                MagickRelinquishMemory(filename as *mut ::core::ffi::c_void);
                filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
        return;
    }
    if free_filename {
        if php_zend_type_core::ptr_is_present(filename.is_null()) {
            MagickRelinquishMemory(filename as *mut ::core::ffi::c_void);
            filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_writeImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut adjoin: zend_bool = false;
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut file: php_imagick_file_t = php_imagick_file_t {
        type_0: ImagickUndefinedType,
        absolute_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        absolute_path_len: 0,
        filename: [0; 4096],
        filename_len: 0,
    };
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
        &raw mut adjoin,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(filename_len) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Can not use empty string as a filename\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !php_imagick_file_init(&raw mut file, filename, filename_len) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid filename provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = php_imagick_write_file(intern, &raw mut file, ImagickWriteImages, adjoin);
    php_imagick_file_deinit(&raw mut file);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, filename);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_drawImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut old_locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    old_locale = php_imagick_set_locale();
    status = MagickDrawImage((*intern).magick_wand, (*internd).drawing_wand);
    php_imagick_restore_locale(old_locale);
    if php_zend_type_core::ptr_is_present(old_locale.is_null()) {
        _efree(old_locale as *mut ::core::ffi::c_void);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to draw image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_annotateImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut angle: ::core::ffi::c_double = 0.;
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut text_len: size_t = 0;
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oddds\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
        &raw mut x,
        &raw mut y,
        &raw mut angle,
        &raw mut text,
        &raw mut text_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    status = MagickAnnotateImage(
        (*intern).magick_wand,
        (*internd).drawing_wand,
        x,
        y,
        angle,
        text,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to annotate image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getImageCompressionQuality(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetImageCompressionQuality((*intern).magick_wand)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageCompressionQuality(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut quality: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut quality,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetImageCompressionQuality((*intern).magick_wand, quality as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set image compression quality\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_compositeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut composite_id: zend_long = 0 as zend_long;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Olll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut composite_id,
        &raw mut x,
        &raw mut y,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickCompositeImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        (*intern_second).magick_wand,
        composite_id as CompositeOperator,
        x as ssize_t,
        y as ssize_t,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_modulateImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut brightness: ::core::ffi::c_double = 0.;
    let mut saturation: ::core::ffi::c_double = 0.;
    let mut hue: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut brightness,
        &raw mut saturation,
        &raw mut hue,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickModulateImage((*intern).magick_wand, brightness, saturation, hue);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to modulate image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_addNoiseImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut noise: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut noise,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAddNoiseImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        noise as NoiseType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to add image noise\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_montageImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut tile_geometry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut thumbnail_geometry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut frame: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tile_geometry_len: size_t = 0;
    let mut thumbnail_geometry_len: size_t = 0;
    let mut frame_len: size_t = 0;
    let mut montage_mode: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ossls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
        &raw mut tile_geometry,
        &raw mut tile_geometry_len,
        &raw mut thumbnail_geometry,
        &raw mut thumbnail_geometry_len,
        &raw mut montage_mode,
        &raw mut frame,
        &raw mut frame_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    tmp_wand = MagickMontageImage(
        (*intern).magick_wand,
        (*internd).drawing_wand,
        tile_geometry,
        thumbnail_geometry,
        montage_mode as MontageMode,
        frame,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Montage image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_affineTransformImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickdraw_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object((*objvar).value.obj as *mut zend_object);
    status = MagickAffineTransformImage((*intern).magick_wand, (*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to affine transform image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_averageImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickAverageImages((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Averaging images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_borderImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
        &raw mut width,
        &raw mut height,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickBorderImage(
        (*intern).magick_wand,
        color_wand,
        width as size_t,
        height as size_t,
    );
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to border image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_thresholdImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut threshold: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut threshold,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickThresholdImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        threshold,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to threshold image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_adaptiveThresholdImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut offset: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAdaptiveThresholdImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        offset as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to adaptive threshold image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sharpenImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSharpenImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sharpen image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_shaveImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickShaveImage((*intern).magick_wand, columns as size_t, rows as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to shave image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_shearImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x_shear: ::core::ffi::c_double = 0.;
    let mut y_shear: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zdd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
        &raw mut x_shear,
        &raw mut y_shear,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickShearImage((*intern).magick_wand, color_wand, x_shear, y_shear);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to shear image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_spliceImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSpliceImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to splice image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_steganoImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_second: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut offset: zend_long = 0;
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    intern_second = php_imagick_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern_second).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickSteganoImage(
        (*intern).magick_wand,
        (*intern_second).magick_wand,
        offset as ssize_t,
    );
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Stegano image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_clone(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"clone\0" as *const u8 as *const ::core::ffi::c_char,
    );
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = CloneMagickWand((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Cloning Imagick object failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_rotateImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut degrees: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
        &raw mut degrees,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickRotateImage((*intern).magick_wand, color_wand, degrees);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to rotate image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_sampleImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSampleImage((*intern).magick_wand, columns as size_t, rows as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to sample image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_solarizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut threshold: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut threshold,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSolarizeImage(
        (*intern).magick_wand,
        threshold as ::core::ffi::c_double,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to solarize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_shadowImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut opacity: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
        &raw mut sigma,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickShadowImage(
        (*intern).magick_wand,
        opacity,
        sigma,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to shadow image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_motionBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut sigma: ::core::ffi::c_double = 0.;
    let mut angle: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut sigma,
        &raw mut angle,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickMotionBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        radius,
        sigma,
        angle,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to motion blur image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_mosaicImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Imagick\0" as *const u8 as *const ::core::ffi::c_char,
        b"mosaicImages\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    MagickSetFirstIterator((*intern).magick_wand);
    tmp_wand = MagickMosaicImages((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Mosaic image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_morphImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut frames: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut frames,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickMorphImages((*intern).magick_wand, frames as size_t);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Morphing images failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_minifyImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickMinifyImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to minify image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_posterizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut levels: zend_long = 0;
    let mut dither: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut levels,
        &raw mut dither,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickPosterizeImage(
        (*intern).magick_wand,
        levels as size_t,
        dither as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to posterize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_radialBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut angle: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut angle,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRadialBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        angle,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to radial blur image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_raiseImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut raise: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llllb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
        &raw mut raise,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRaiseImage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
        raise as MagickBooleanType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to raise image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_blackThresholdImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickBlackThresholdImage((*intern).magick_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to black threshold image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_resampleImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut xRes: ::core::ffi::c_double = 0.;
    let mut yRes: ::core::ffi::c_double = 0.;
    let mut blur: ::core::ffi::c_double = 0.;
    let mut filter: zend_long = 0 as zend_long;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut xRes,
        &raw mut yRes,
        &raw mut filter,
        &raw mut blur,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickResampleImage(
        (*intern).magick_wand,
        xRes,
        yRes,
        filter as FilterTypes,
        blur,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to resample image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_resizeImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut blur: ::core::ffi::c_double = 0.;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut new_width: zend_long = 0;
    let mut new_height: zend_long = 0;
    let mut filter: zend_long = 0 as zend_long;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut bestfit: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut legacy: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llld|bb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut filter,
        &raw mut blur,
        &raw mut bestfit,
        &raw mut legacy,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    if !php_imagick_thumbnail_dimensions(
        (*intern).magick_wand,
        bestfit,
        width,
        height,
        &raw mut new_width,
        &raw mut new_height,
        legacy,
    ) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Invalid image geometry\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    status = MagickResizeImage(
        (*intern).magick_wand,
        new_width as size_t,
        new_height as size_t,
        filter as FilterTypes,
        blur,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to resize image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_rollImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRollImage((*intern).magick_wand, x as ssize_t, y as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to roll image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_appendImages(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut tmp_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut stack: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut stack,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    tmp_wand = MagickAppendImages((*intern).magick_wand, stack as MagickBooleanType);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to append images\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_whiteThresholdImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    color_wand = php_imagick_zval_to_pixelwand(param, IMAGICK_CLASS, &raw mut allocated);
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        return;
    }
    status = MagickWhiteThresholdImage((*intern).magick_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to white threshold image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getPixelIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getPixelRegionIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelRegionIterator(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        columns as size_t,
        rows as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getCompression(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetCompression((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getCompressionQuality(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetCompressionQuality((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getCopyright(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut copyright: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    copyright = MagickGetCopyright() as *mut ::core::ffi::c_char;
    let mut _s: *const ::core::ffi::c_char = copyright;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getConfigureOptions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut number_options: size_t = 0;
    let mut pattern: *mut ::core::ffi::c_char = b"*\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut pattern_len: size_t = 0;
    let mut result: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut option_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    result = MagickQueryConfigureOptions(pattern, &raw mut number_options);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < number_options {
        option_value = MagickQueryConfigureOption(*result.offset(i as isize));
        add_assoc_string(return_value, *result.offset(i as isize), option_value);
        DestroyString(*result.offset(i as isize));
        DestroyString(option_value);
        i = i.wrapping_add(1);
    }
    RelinquishMagickMemory(result as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getFeatures(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut features: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    features = GetMagickFeatures();
    let mut _s: *const ::core::ffi::c_char = features;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getFilename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    filename = MagickGetFilename((*intern).magick_wand);
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        let mut _s: *const ::core::ffi::c_char = filename;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(filename.is_null()) {
            MagickRelinquishMemory(filename as *mut ::core::ffi::c_void);
            filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    format = MagickGetFormat((*intern).magick_wand);
    if php_zend_type_core::ptr_is_present(format.is_null()) {
        let mut _s: *const ::core::ffi::c_char = format;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(format.is_null()) {
            MagickRelinquishMemory(format as *mut ::core::ffi::c_void);
            format = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getHomeURL(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut home_url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    home_url = MagickGetHomeURL();
    if php_zend_type_core::ptr_is_present(home_url.is_null()) {
        let mut _s: *const ::core::ffi::c_char = home_url;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(home_url.is_null()) {
            MagickRelinquishMemory(home_url as *mut ::core::ffi::c_void);
            home_url = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getInterlaceScheme(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetInterlaceScheme((*intern).magick_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    value = MagickGetOption((*intern).magick_wand, key);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            MagickRelinquishMemory(value as *mut ::core::ffi::c_void);
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getPackageName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut package_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    package_name = MagickGetPackageName() as *mut ::core::ffi::c_char;
    let mut _s: *const ::core::ffi::c_char = package_name;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getPage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: size_t = 0;
    let mut height: size_t = 0;
    let mut x: ssize_t = 0;
    let mut y: ssize_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickGetPage(
        (*intern).magick_wand,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get page\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"width\0" as *const u8 as *const ::core::ffi::c_char,
        width as zend_long,
    );
    add_assoc_long(
        return_value,
        b"height\0" as *const u8 as *const ::core::ffi::c_char,
        height as zend_long,
    );
    add_assoc_long(
        return_value,
        b"x\0" as *const u8 as *const ::core::ffi::c_char,
        x as zend_long,
    );
    add_assoc_long(
        return_value,
        b"y\0" as *const u8 as *const ::core::ffi::c_char,
        y as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getHdriEnabled(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getQuantum(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut range: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    MagickGetQuantumRange(&raw mut range);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = range as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getQuantumDepth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut quantum_depth: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut depth: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    quantum_depth = MagickGetQuantumDepth(&raw mut depth);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"quantumDepthLong\0" as *const u8 as *const ::core::ffi::c_char,
        depth as zend_long,
    );
    add_assoc_string(
        return_value,
        b"quantumDepthString\0" as *const u8 as *const ::core::ffi::c_char,
        quantum_depth as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getQuantumRange(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut quantum_range: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut range: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    quantum_range = MagickGetQuantumRange(&raw mut range);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"quantumRangeLong\0" as *const u8 as *const ::core::ffi::c_char,
        range as zend_long,
    );
    add_assoc_string(
        return_value,
        b"quantumRangeString\0" as *const u8 as *const ::core::ffi::c_char,
        quantum_range as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getReleaseDate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut release_date: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    release_date = MagickGetReleaseDate() as *mut ::core::ffi::c_char;
    let mut _s: *const ::core::ffi::c_char = release_date;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getResource(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut resource_type: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut resource_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = MagickGetResource(resource_type as ResourceType) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getResourceLimit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut resource_type: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut resource_type,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = MagickGetResourceLimit(resource_type as ResourceType)
        as ::core::ffi::c_double;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getSamplingFactors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut sampling_factors: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut i: ::core::ffi::c_ulong = 0;
    let mut number_factors: size_t = 0 as size_t;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    sampling_factors = MagickGetSamplingFactors(
        (*intern).magick_wand,
        &raw mut number_factors,
    );
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_ulong;
    while (i as size_t) < number_factors {
        add_next_index_double(return_value, *sampling_factors.offset(i as isize));
        i = i.wrapping_add(1);
    }
    MagickRelinquishMemory(sampling_factors as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut columns: size_t = 0;
    let mut rows: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickGetSize((*intern).magick_wand, &raw mut columns, &raw mut rows);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to get size\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"columns\0" as *const u8 as *const ::core::ffi::c_char,
        columns as zend_long,
    );
    add_assoc_long(
        return_value,
        b"rows\0" as *const u8 as *const ::core::ffi::c_char,
        rows as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getVersion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut version_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut version_number: size_t = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    version_string = MagickGetVersion(&raw mut version_number)
        as *mut ::core::ffi::c_char;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        return_value,
        b"versionNumber\0" as *const u8 as *const ::core::ffi::c_char,
        version_number as zend_long,
    );
    add_assoc_string(
        return_value,
        b"versionString\0" as *const u8 as *const ::core::ffi::c_char,
        version_string,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setBackgroundColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut background_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    let mut allocated: zend_bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    background_wand = php_imagick_zval_to_pixelwand(
        param,
        IMAGICK_CLASS,
        &raw mut allocated,
    );
    if php_zend_type_core::ptr_is_absent(background_wand.is_null()) {
        return;
    }
    status = MagickSetBackgroundColor((*intern).magick_wand, background_wand);
    if allocated {
        background_wand = DestroyPixelWand(background_wand);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set background color\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setCompression(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut compression: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut compression,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetCompression((*intern).magick_wand, compression as CompressionType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set compression\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setCompressionQuality(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut quality: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut quality,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetCompressionQuality((*intern).magick_wand, quality as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set compression quality\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setFilename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetFilename((*intern).magick_wand, filename);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set filename\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut format_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut format,
        &raw mut format_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetFormat((*intern).magick_wand, format);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set format\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setInterlaceScheme(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut schema: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut schema,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetInterlaceScheme((*intern).magick_wand, schema as InterlaceType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set interlace scheme\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut value_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetOption((*intern).magick_wand, key, value);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set option\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setPage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut x: zend_long = 0;
    let mut y: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
        &raw mut height,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetPage(
        (*intern).magick_wand,
        width as size_t,
        height as size_t,
        x as ssize_t,
        y as ssize_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set page\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setImageProgressMonitor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut rc: php_imagick_rw_result_t = IMAGICK_RW_OK;
    if !imagick_globals.progress_monitor {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Progress monitoring is disabled in ini-settings\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    rc = php_imagick_file_access_check(filename);
    if rc as ::core::ffi::c_uint
        != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_rw_fail_to_exception((*intern).magick_wand, rc, filename);
        return;
    }
    if php_zend_type_core::ptr_is_present((*intern).progress_monitor_name.is_null()) {
        _efree((*intern).progress_monitor_name as *mut ::core::ffi::c_void);
    }
    (*intern).progress_monitor_name = _estrdup(filename);
    MagickSetImageProgressMonitor(
        (*intern).magick_wand,
        Some(
            php_imagick_progress_monitor
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    MagickOffsetType,
                    MagickSizeType,
                    *mut ::core::ffi::c_void,
                ) -> MagickBooleanType,
        ),
        intern as *mut ::core::ffi::c_void,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setProgressMonitor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut user_callback: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut callback: *mut php_imagick_callback = ::core::ptr::null_mut::<
        php_imagick_callback,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut user_callback,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(user_callback.is_null())
        || !zend_is_callable(
            user_callback,
            0 as uint32_t,
            ::core::ptr::null_mut::<*mut zend_string>(),
        )
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"First argument to setProgressMonitor is expected to be a valid callback\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    callback = (if 0 != 0 {
        if ::core::mem::size_of::<php_imagick_callback>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_imagick_callback>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_imagick_callback>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_imagick_callback>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_imagick_callback>() as size_t)
    }) as *mut php_imagick_callback;
    (*callback).previous_callback = imagick_globals.progress_callback
        as *mut _php_imagick_callback;
    let mut _pz: *mut zval = user_callback;
    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    let mut _z1: *mut zval = &raw mut (*callback).user_callback;
    let mut _z2: *const zval = user_callback;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    imagick_globals.progress_callback = callback;
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    MagickSetImageProgressMonitor(
        (*intern).magick_wand,
        Some(
            php_imagick_progress_monitor_callable
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    MagickOffsetType,
                    MagickSizeType,
                    *mut ::core::ffi::c_void,
                ) -> MagickBooleanType,
        ),
        callback as *mut ::core::ffi::c_void,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setResourceLimit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut type_0: zend_long = 0;
    let mut limit: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
        &raw mut limit,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSetResourceLimit(type_0 as ResourceType, limit as MagickSizeType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to set resource limit\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut x_resolution: ::core::ffi::c_double = 0.;
    let mut y_resolution: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x_resolution,
        &raw mut y_resolution,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetResolution((*intern).magick_wand, x_resolution, y_resolution);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set resolution\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setSamplingFactors(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut factors: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut elements: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut factors,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    double_array = php_imagick_zval_to_double_array(factors, &raw mut elements);
    if php_zend_type_core::ptr_is_absent(double_array.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Can't read array\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetSamplingFactors(
        (*intern).magick_wand,
        elements as size_t,
        double_array,
    );
    _efree(double_array as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set sampling factors\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut columns: zend_long = 0;
    let mut rows: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetSize((*intern).magick_wand, columns as size_t, rows as size_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set size\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setType(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut type_0: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetType((*intern).magick_wand, type_0 as ImageType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to set type\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_brightnessContrastImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut brightness: ::core::ffi::c_double = 0.;
    let mut contrast: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut brightness,
        &raw mut contrast,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickBrightnessContrastImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        brightness,
        contrast,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to brightnesscontrastimage\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_imagick_getKernelInfo(
    mut color_matrix: *const ::core::ffi::c_double,
    order: size_t,
) -> *mut KernelInfo {
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    kernel_info = AcquireKernelInfo(::core::ptr::null::<::core::ffi::c_char>());
    if php_zend_type_core::ptr_is_absent(kernel_info.is_null()) {
        return ::core::ptr::null_mut::<KernelInfo>();
    }
    (*kernel_info).width = order;
    (*kernel_info).height = order;
    (*kernel_info).values = AcquireAlignedMemory(
        order,
        order.wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    ) as *mut ::core::ffi::c_double;
    memcpy(
        (*kernel_info).values as *mut ::core::ffi::c_void,
        color_matrix as *const ::core::ffi::c_void,
        order
            .wrapping_mul(order)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    );
    return kernel_info;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_colorMatrixImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_matrix_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut colors: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut order: size_t = 0 as size_t;
    let mut num_elements: zend_long = 0 as zend_long;
    let mut kernel_color_matrix: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut color_matrix_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    colors = php_imagick_zval_to_double_array(color_matrix_array, &raw mut num_elements);
    if php_zend_type_core::ptr_is_absent(colors.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Unable to read color matrix array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if num_elements == 25 as zend_long {
        order = 5 as size_t;
    } else if num_elements == 36 as zend_long {
        order = 6 as size_t;
    } else {
        _efree(colors as *mut ::core::ffi::c_void);
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Color matrix array must be 5x5 or 6x6\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    kernel_color_matrix = php_imagick_getKernelInfo(colors, order);
    status = MagickColorMatrixImage((*intern).magick_wand, kernel_color_matrix);
    (*kernel_color_matrix).values = NULL as *mut ::core::ffi::c_double;
    kernel_color_matrix = DestroyKernelInfo(kernel_color_matrix);
    _efree(colors as *mut ::core::ffi::c_void);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to colormatriximage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_selectiveBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut brightness: ::core::ffi::c_double = 0.;
    let mut contrast: ::core::ffi::c_double = 0.;
    let mut threshold: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddd|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut brightness,
        &raw mut contrast,
        &raw mut threshold,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickSelectiveBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        brightness,
        contrast,
        threshold,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to selectiveblurimage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_rotationalBlurImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut angle: ::core::ffi::c_double = 0.;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut angle,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickRotationalBlurImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        angle,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to rotational blur image\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_statisticImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut type_0: zend_long = 0;
    let mut width: zend_long = 0;
    let mut height: zend_long = 0;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
        &raw mut width,
        &raw mut height,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickStatisticImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        type_0 as StatisticType,
        width as size_t,
        height as size_t,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to statisticImage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_subimageMatch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut best_match_offset: RectangleInfo = _RectangleInfo {
        width: 0,
        height: 0,
        x: 0,
        y: 0,
    };
    let mut similarity: ::core::ffi::c_double = 0.;
    let mut similarity_threshold: ::core::ffi::c_double = 0.0f64;
    let mut reference_obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut reference_intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut intern_return: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut z_similarity: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_best_match_offset: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut new_wand: *mut MagickWand = ::core::ptr::null_mut::<MagickWand>();
    let mut metric: zend_long = 0 as zend_long;
    let mut param_string: *mut ::core::ffi::c_char = b"O|z/z/dl\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        param_string,
        &raw mut reference_obj,
        php_imagick_sc_entry,
        &raw mut z_best_match_offset,
        &raw mut z_similarity,
        &raw mut similarity_threshold,
        &raw mut metric,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    reference_intern = php_imagick_fetch_object(
        (*reference_obj).value.obj as *mut zend_object,
    );
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    new_wand = MagickSimilarityImage(
        (*intern).magick_wand,
        (*reference_intern).magick_wand,
        &raw mut best_match_offset,
        &raw mut similarity,
    );
    if php_zend_type_core::ptr_is_absent(new_wand.is_null()) {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"subimagematch failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(z_similarity.is_null()) {
        let mut __z: *mut zval = z_similarity;
        (*__z).value.dval = similarity;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(z_best_match_offset.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = z_best_match_offset;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_long(
            z_best_match_offset,
            b"x\0" as *const u8 as *const ::core::ffi::c_char,
            best_match_offset.x as zend_long,
        );
        add_assoc_long(
            z_best_match_offset,
            b"y\0" as *const u8 as *const ::core::ffi::c_char,
            best_match_offset.y as zend_long,
        );
        add_assoc_long(
            z_best_match_offset,
            b"width\0" as *const u8 as *const ::core::ffi::c_char,
            best_match_offset.width as zend_long,
        );
        add_assoc_long(
            z_best_match_offset,
            b"height\0" as *const u8 as *const ::core::ffi::c_char,
            best_match_offset.height as zend_long,
        );
    }
    object_init_ex(return_value, php_imagick_sc_entry);
    intern_return = php_imagick_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_magickwand(intern_return, new_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setRegistry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut status: MagickBooleanType = MagickFalse;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut value_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut value,
        &raw mut value_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    status = SetImageRegistry(
        StringRegistryType,
        key,
        value as *const ::core::ffi::c_void,
        ::core::ptr::null_mut::<ExceptionInfo>(),
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getRegistry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut ex_info: *mut ExceptionInfo = ::core::ptr::null_mut::<ExceptionInfo>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ex_info = AcquireExceptionInfo();
    value = GetImageRegistry(StringRegistryType, key, ex_info)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::value_is_nonzero((*ex_info).severity as ::core::ffi::c_uint) {
        zend_throw_exception_ex(
            php_imagick_exception_class_entry,
            1 as zend_long,
            b"Imagick::getRegistry exception (%s) \0" as *const u8
                as *const ::core::ffi::c_char,
            (*ex_info).reason,
        );
        ex_info = DestroyExceptionInfo(ex_info);
        return;
    }
    ex_info = DestroyExceptionInfo(ex_info);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut _s: *const ::core::ffi::c_char = value;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            MagickRelinquishMemory(value as *mut ::core::ffi::c_void);
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_listRegistry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut registry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    ResetImageRegistryIterator();
    loop {
        registry = GetNextImageRegistry();
        if php_zend_type_core::ptr_is_absent(registry.is_null()) {
            break;
        }
        value = GetImageRegistry(
            StringRegistryType,
            registry,
            ::core::ptr::null_mut::<ExceptionInfo>(),
        ) as *mut ::core::ffi::c_char;
        add_assoc_string(return_value, registry, value);
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            MagickRelinquishMemory(value as *mut ::core::ffi::c_void);
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_morphology(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut kernel: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut morphologyMethod: zend_long = 0;
    let mut iterations: zend_long = 0;
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llO|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut morphologyMethod,
        &raw mut iterations,
        &raw mut objvar,
        php_imagickkernel_sc_entry,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    kernel = php_imagickkernel_fetch_object((*objvar).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*kernel).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        return;
    }
    status = MagickMorphologyImageChannel(
        (*intern).magick_wand,
        channel as ChannelType,
        morphologyMethod as MorphologyMethod,
        iterations as ssize_t,
        (*kernel).kernel_info,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to morphology image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_filter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut kernel: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: ChannelType = UndefinedChannel;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickkernel_sc_entry,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    kernel = php_imagickkernel_fetch_object((*objvar).value.obj as *mut zend_object);
    if (*(*kernel).kernel_info).width.wrapping_rem(2 as size_t) != 1 as size_t {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Only odd-sized, square kernels can be applied as a filter.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*kernel).kernel_info).width != (*(*kernel).kernel_info).height {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Only odd-sized, square kernels can be applied as a filter.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(channel as ::core::ffi::c_uint) {
        status = MagickFilterImage((*intern).magick_wand, (*kernel).kernel_info);
    } else {
        status = MagickFilterImageChannel(
            (*intern).magick_wand,
            channel,
            (*kernel).kernel_info,
        );
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Failed to filter image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_setAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut antialias: zend_bool = false;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut antialias,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickSetAntialias((*intern).magick_wand, antialias as MagickBooleanType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to setAntiAlias\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_getAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut antialias: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    antialias = MagickGetAntialias((*intern).magick_wand);
    if antialias as ::core::ffi::c_uint
        == MagickTrue as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_colorDecisionListImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut color_correction_collection: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ccc_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut color_correction_collection,
        &raw mut ccc_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = MagickColorDecisionListImage(
        (*intern).magick_wand,
        color_correction_collection,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to colorDecisionListImage\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_optimizeImageTransparency(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickOptimizeImageTransparency((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Optimize image transparency failed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_autoGammaImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut channel: zend_long = DefaultChannels as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut channel,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAutoGammaImageChannel((*intern).magick_wand, channel as ChannelType);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"autoGammaImage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_autoOrient(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickAutoOrientImage((*intern).magick_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable autoOrient image\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_compositeImageGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut image_to_composite: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut composite: zend_long = 0;
    let mut gravity: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagick_sc_entry,
        &raw mut composite,
        &raw mut gravity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    image_to_composite = php_imagick_fetch_object(
        (*objvar).value.obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*image_to_composite).magick_wand)
        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickCompositeImageGravity(
        (*intern).magick_wand,
        (*image_to_composite).magick_wand,
        composite as CompositeOperator,
        gravity as GravityType,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Unable to compositeImageGravity\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Imagick_localContrastImage(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut radius: ::core::ffi::c_double = 0.;
    let mut strength: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut radius,
        &raw mut strength,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    status = MagickLocalContrastImage((*intern).magick_wand, radius, strength);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            (*intern).magick_wand,
            b"Failed to localContrastImage\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
