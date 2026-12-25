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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
    );
    fn add_next_index_double(arg: *mut zval, d: ::core::ffi::c_double) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn MagickRelinquishMemory(_: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn DestroyDrawInfo(_: *mut DrawInfo) -> *mut DrawInfo;
    fn DestroyPixelWand(_: *mut PixelWand) -> *mut PixelWand;
    fn NewPixelWand() -> *mut PixelWand;
    fn DrawGetTextAlignment(_: *const DrawingWand) -> AlignType;
    fn DrawGetTextEncoding(_: *const DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetDensity(_: *const DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetFont(_: *const DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetFontFamily(_: *const DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetVectorGraphics(_: *mut DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetClipPath(_: *const DrawingWand) -> *mut ::core::ffi::c_char;
    fn DrawGetClipUnits(_: *const DrawingWand) -> ClipPathUnits;
    fn DrawGetTextDecoration(_: *const DrawingWand) -> DecorationType;
    fn DrawGetTextDirection(_: *const DrawingWand) -> DirectionType;
    fn DrawGetFillOpacity(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetFontSize(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetOpacity(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetStrokeDashArray(
        _: *const DrawingWand,
        _: *mut size_t,
    ) -> *mut ::core::ffi::c_double;
    fn DrawGetStrokeDashOffset(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetStrokeOpacity(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetStrokeWidth(_: *const DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetTextKerning(_: *mut DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetTextInterlineSpacing(_: *mut DrawingWand) -> ::core::ffi::c_double;
    fn DrawGetTextInterwordSpacing(_: *mut DrawingWand) -> ::core::ffi::c_double;
    fn PeekDrawingWand(_: *const DrawingWand) -> *mut DrawInfo;
    fn CloneDrawingWand(_: *const DrawingWand) -> *mut DrawingWand;
    fn AcquireDrawingWand(_: *const DrawInfo, _: *mut Image) -> *mut DrawingWand;
    fn DrawGetFillRule(_: *const DrawingWand) -> FillRule;
    fn DrawGetClipRule(_: *const DrawingWand) -> FillRule;
    fn DrawGetGravity(_: *const DrawingWand) -> GravityType;
    fn DrawGetStrokeLineCap(_: *const DrawingWand) -> LineCap;
    fn DrawGetStrokeLineJoin(_: *const DrawingWand) -> LineJoin;
    fn DrawGetStrokeAntialias(_: *const DrawingWand) -> MagickBooleanType;
    fn DrawPushPattern(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn DrawRender(_: *mut DrawingWand) -> MagickBooleanType;
    fn DrawSetClipPath(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetDensity(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetFillPatternURL(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetFont(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetFontFamily(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetFontResolution(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn DrawSetStrokeDashArray(
        _: *mut DrawingWand,
        _: size_t,
        _: *const ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn DrawSetStrokePatternURL(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn DrawSetVectorGraphics(
        _: *mut DrawingWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn PopDrawingWand(_: *mut DrawingWand) -> MagickBooleanType;
    fn PushDrawingWand(_: *mut DrawingWand) -> MagickBooleanType;
    fn DrawGetFontResolution(
        _: *const DrawingWand,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
    ) -> MagickBooleanType;
    fn DrawComposite(
        _: *mut DrawingWand,
        _: CompositeOperator,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: *mut MagickWand,
    ) -> MagickBooleanType;
    fn DrawGetTextAntialias(_: *const DrawingWand) -> MagickBooleanType;
    fn DrawPopPattern(_: *mut DrawingWand) -> MagickBooleanType;
    fn DrawGetFontStretch(_: *const DrawingWand) -> StretchType;
    fn DrawGetFontStyle(_: *const DrawingWand) -> StyleType;
    fn DrawGetFontWeight(_: *const DrawingWand) -> size_t;
    fn DrawGetStrokeMiterLimit(_: *const DrawingWand) -> size_t;
    fn DrawResetVectorGraphics(_: *mut DrawingWand);
    fn DrawGetBorderColor(_: *const DrawingWand, _: *mut PixelWand);
    fn DrawCircle(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawColor(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: PaintMethod,
    );
    fn DrawBezier(_: *mut DrawingWand, _: size_t, _: *const PointInfo);
    fn DrawEllipse(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawGetFillColor(_: *const DrawingWand, _: *mut PixelWand);
    fn DrawGetStrokeColor(_: *const DrawingWand, _: *mut PixelWand);
    fn DrawSetTextKerning(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetTextInterlineSpacing(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetTextInterwordSpacing(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawGetTextUnderColor(_: *const DrawingWand, _: *mut PixelWand);
    fn DrawLine(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawMatte(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: PaintMethod,
    );
    fn DrawPathClose(_: *mut DrawingWand);
    fn DrawPathCurveToAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToQuadraticBezierAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToQuadraticBezierRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToQuadraticBezierSmoothAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToQuadraticBezierSmoothRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToSmoothAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathCurveToSmoothRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathEllipticArcAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: MagickBooleanType,
        _: MagickBooleanType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathEllipticArcRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: MagickBooleanType,
        _: MagickBooleanType,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathFinish(_: *mut DrawingWand);
    fn DrawPathLineToAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathLineToRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathLineToHorizontalAbsolute(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawPathLineToHorizontalRelative(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawPathLineToVerticalAbsolute(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawPathLineToVerticalRelative(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawPathMoveToAbsolute(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathMoveToRelative(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPathStart(_: *mut DrawingWand);
    fn DrawPoint(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawPolygon(_: *mut DrawingWand, _: size_t, _: *const PointInfo);
    fn DrawPolyline(_: *mut DrawingWand, _: size_t, _: *const PointInfo);
    fn DrawPopClipPath(_: *mut DrawingWand);
    fn DrawPopDefs(_: *mut DrawingWand);
    fn DrawPushClipPath(_: *mut DrawingWand, _: *const ::core::ffi::c_char);
    fn DrawPushDefs(_: *mut DrawingWand);
    fn DrawRectangle(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn ClearDrawingWand(_: *mut DrawingWand);
    fn DrawRotate(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawRoundRectangle(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawScale(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawSetBorderColor(_: *mut DrawingWand, _: *const PixelWand);
    fn DrawSetClipRule(_: *mut DrawingWand, _: FillRule);
    fn DrawSetClipUnits(_: *mut DrawingWand, _: ClipPathUnits);
    fn DrawSetFillColor(_: *mut DrawingWand, _: *const PixelWand);
    fn DrawSetFillOpacity(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetFillRule(_: *mut DrawingWand, _: FillRule);
    fn DrawSetFontSize(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetFontStretch(_: *mut DrawingWand, _: StretchType);
    fn DrawSetFontStyle(_: *mut DrawingWand, _: StyleType);
    fn DrawSetFontWeight(_: *mut DrawingWand, _: size_t);
    fn DrawSetGravity(_: *mut DrawingWand, _: GravityType);
    fn DrawSetOpacity(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetStrokeAntialias(_: *mut DrawingWand, _: MagickBooleanType);
    fn DrawSetStrokeColor(_: *mut DrawingWand, _: *const PixelWand);
    fn DrawSetStrokeDashOffset(_: *mut DrawingWand, dashoffset: ::core::ffi::c_double);
    fn DrawSetStrokeLineCap(_: *mut DrawingWand, _: LineCap);
    fn DrawSetStrokeLineJoin(_: *mut DrawingWand, _: LineJoin);
    fn DrawSetStrokeMiterLimit(_: *mut DrawingWand, _: size_t);
    fn DrawSetStrokeOpacity(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetStrokeWidth(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSetTextAlignment(_: *mut DrawingWand, _: AlignType);
    fn DrawSetTextAntialias(_: *mut DrawingWand, _: MagickBooleanType);
    fn DrawSetTextDecoration(_: *mut DrawingWand, _: DecorationType);
    fn DrawSetTextDirection(_: *mut DrawingWand, _: DirectionType);
    fn DrawSetTextEncoding(_: *mut DrawingWand, _: *const ::core::ffi::c_char);
    fn DrawSetTextUnderColor(_: *mut DrawingWand, _: *const PixelWand);
    fn DrawSetViewbox(
        _: *mut DrawingWand,
        _: ssize_t,
        _: ssize_t,
        _: ssize_t,
        _: ssize_t,
    );
    fn DrawSkewX(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawSkewY(_: *mut DrawingWand, _: ::core::ffi::c_double);
    fn DrawTranslate(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawAffine(_: *mut DrawingWand, _: *const AffineMatrix);
    fn DrawAnnotation(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: *const ::core::ffi::c_uchar,
    );
    fn DrawArc(
        _: *mut DrawingWand,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
        _: ::core::ffi::c_double,
    );
    fn DrawComment(_: *mut DrawingWand, _: *const ::core::ffi::c_char);
    static mut php_imagick_sc_entry: *mut zend_class_entry;
    static mut php_imagickdraw_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixel_sc_entry: *mut zend_class_entry;
    fn php_imagick_check_font(
        font: *mut ::core::ffi::c_char,
        font_len: ::core::ffi::c_int,
    ) -> zend_bool;
    fn php_imagick_zval_to_pointinfo_array(
        coordinate_array: *mut zval,
        num_elements: *mut ::core::ffi::c_int,
    ) -> *mut PointInfo;
    fn php_imagick_zval_to_double_array(
        param_array: *mut zval,
        num_elements: *mut zend_long,
    ) -> *mut ::core::ffi::c_double;
    fn php_imagick_file_access_check(
        filename: *const ::core::ffi::c_char,
    ) -> php_imagick_rw_result_t;
    fn php_imagick_zval_to_pixelwand(
        param: *mut zval,
        caller: php_imagick_class_type_t,
        allocated: *mut zend_bool,
    ) -> *mut PixelWand;
    fn php_imagick_set_locale() -> *mut ::core::ffi::c_char;
    fn php_imagick_restore_locale(old_locale: *const ::core::ffi::c_char);
    fn php_imagick_replace_drawingwand(
        obj: *mut php_imagickdraw_object,
        new_wand: *mut DrawingWand,
    );
    fn php_imagick_replace_pixelwand(
        obj: *mut php_imagickpixel_object,
        new_wand: *mut PixelWand,
    );
    fn php_imagick_ensure_not_empty(magick_wand: *mut MagickWand) -> zend_bool;
    fn php_imagick_convert_imagickdraw_exception(
        drawing_wand: *mut DrawingWand,
        default_message: *const ::core::ffi::c_char,
    );
    fn php_imagick_imagickdraw_rw_fail_to_exception(
        drawing_wand: *mut DrawingWand,
        rc: php_imagick_rw_result_t,
        filename: *const ::core::ffi::c_char,
    );
    fn php_imagick_throw_exception(
        type_0: php_imagick_class_type_t,
        description: *const ::core::ffi::c_char,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
pub type zend_bool = bool;
pub type MagickWand = _MagickWand;
pub type MagickDoubleType = ::core::ffi::c_double;
pub type Quantum = ::core::ffi::c_ushort;
pub type MagickRealType = MagickDoubleType;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _AffineMatrix {
    pub sx: ::core::ffi::c_double,
    pub rx: ::core::ffi::c_double,
    pub ry: ::core::ffi::c_double,
    pub sy: ::core::ffi::c_double,
    pub tx: ::core::ffi::c_double,
    pub ty: ::core::ffi::c_double,
}
pub type AffineMatrix = _AffineMatrix;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MagickPixelPacket {
    pub storage_class: ClassType,
    pub colorspace: ColorspaceType,
    pub matte: MagickBooleanType,
    pub fuzz: ::core::ffi::c_double,
    pub depth: size_t,
    pub red: MagickRealType,
    pub green: MagickRealType,
    pub blue: MagickRealType,
    pub opacity: MagickRealType,
    pub index: MagickRealType,
}
pub type MagickPixelPacket = _MagickPixelPacket;
pub type ComplianceType = ::core::ffi::c_uint;
pub const AllCompliance: ComplianceType = 2147483647;
pub const MVGCompliance: ComplianceType = 8;
pub const XPMCompliance: ComplianceType = 4;
pub const X11Compliance: ComplianceType = 2;
pub const SVGCompliance: ComplianceType = 1;
pub const CSSCompliance: ComplianceType = 1;
pub const NoCompliance: ComplianceType = 0;
pub const UndefinedCompliance: ComplianceType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _SegmentInfo {
    pub x1: ::core::ffi::c_double,
    pub y1: ::core::ffi::c_double,
    pub x2: ::core::ffi::c_double,
    pub y2: ::core::ffi::c_double,
}
pub type SegmentInfo = _SegmentInfo;
pub type StretchType = ::core::ffi::c_uint;
pub const AnyStretch: StretchType = 10;
pub const UltraExpandedStretch: StretchType = 9;
pub const ExtraExpandedStretch: StretchType = 8;
pub const ExpandedStretch: StretchType = 7;
pub const SemiExpandedStretch: StretchType = 6;
pub const SemiCondensedStretch: StretchType = 5;
pub const CondensedStretch: StretchType = 4;
pub const ExtraCondensedStretch: StretchType = 3;
pub const UltraCondensedStretch: StretchType = 2;
pub const NormalStretch: StretchType = 1;
pub const UndefinedStretch: StretchType = 0;
pub type StyleType = ::core::ffi::c_uint;
pub const BoldStyle: StyleType = 5;
pub const AnyStyle: StyleType = 4;
pub const ObliqueStyle: StyleType = 3;
pub const ItalicStyle: StyleType = 2;
pub const NormalStyle: StyleType = 1;
pub const UndefinedStyle: StyleType = 0;
pub type AlignType = ::core::ffi::c_uint;
pub const RightAlign: AlignType = 3;
pub const CenterAlign: AlignType = 2;
pub const LeftAlign: AlignType = 1;
pub const UndefinedAlign: AlignType = 0;
pub type ClipPathUnits = ::core::ffi::c_uint;
pub const ObjectBoundingBox: ClipPathUnits = 3;
pub const UserSpaceOnUse: ClipPathUnits = 2;
pub const UserSpace: ClipPathUnits = 1;
pub const UndefinedPathUnits: ClipPathUnits = 0;
pub type DecorationType = ::core::ffi::c_uint;
pub const LineThroughDecoration: DecorationType = 4;
pub const OverlineDecoration: DecorationType = 3;
pub const UnderlineDecoration: DecorationType = 2;
pub const NoDecoration: DecorationType = 1;
pub const UndefinedDecoration: DecorationType = 0;
pub type DirectionType = ::core::ffi::c_uint;
pub const TopToBottomDirection: DirectionType = 3;
pub const LeftToRightDirection: DirectionType = 2;
pub const RightToLeftDirection: DirectionType = 1;
pub const UndefinedDirection: DirectionType = 0;
pub type FillRule = ::core::ffi::c_uint;
pub const NonZeroRule: FillRule = 2;
pub const EvenOddRule: FillRule = 1;
pub const UndefinedRule: FillRule = 0;
pub type GradientType = ::core::ffi::c_uint;
pub const RadialGradient: GradientType = 2;
pub const LinearGradient: GradientType = 1;
pub const UndefinedGradient: GradientType = 0;
pub type LineCap = ::core::ffi::c_uint;
pub const SquareCap: LineCap = 3;
pub const RoundCap: LineCap = 2;
pub const ButtCap: LineCap = 1;
pub const UndefinedCap: LineCap = 0;
pub type LineJoin = ::core::ffi::c_uint;
pub const BevelJoin: LineJoin = 3;
pub const RoundJoin: LineJoin = 2;
pub const MiterJoin: LineJoin = 1;
pub const UndefinedJoin: LineJoin = 0;
pub type PaintMethod = ::core::ffi::c_uint;
pub const ResetMethod: PaintMethod = 5;
pub const FillToBorderMethod: PaintMethod = 4;
pub const FloodfillMethod: PaintMethod = 3;
pub const ReplaceMethod: PaintMethod = 2;
pub const PointMethod: PaintMethod = 1;
pub const UndefinedMethod: PaintMethod = 0;
pub type ReferenceType = ::core::ffi::c_uint;
pub const GradientReference: ReferenceType = 1;
pub const UndefinedReference: ReferenceType = 0;
pub type SpreadMethod = ::core::ffi::c_uint;
pub const RepeatSpread: SpreadMethod = 3;
pub const ReflectSpread: SpreadMethod = 2;
pub const PadSpread: SpreadMethod = 1;
pub const UndefinedSpread: SpreadMethod = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _PointInfo {
    pub x: ::core::ffi::c_double,
    pub y: ::core::ffi::c_double,
}
pub type PointInfo = _PointInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _StopInfo {
    pub color: MagickPixelPacket,
    pub offset: MagickRealType,
}
pub type StopInfo = _StopInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GradientInfo {
    pub type_0: GradientType,
    pub bounding_box: RectangleInfo,
    pub gradient_vector: SegmentInfo,
    pub stops: *mut StopInfo,
    pub number_stops: size_t,
    pub spread: SpreadMethod,
    pub debug: MagickBooleanType,
    pub signature: size_t,
    pub center: PointInfo,
    pub radius: MagickRealType,
    pub angle: MagickRealType,
    pub radii: PointInfo,
}
pub type GradientInfo = _GradientInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ElementReference {
    pub id: *mut ::core::ffi::c_char,
    pub type_0: ReferenceType,
    pub gradient: GradientInfo,
    pub signature: size_t,
    pub previous: *mut _ElementReference,
    pub next: *mut _ElementReference,
}
pub type ElementReference = _ElementReference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _DrawInfo {
    pub primitive: *mut ::core::ffi::c_char,
    pub geometry: *mut ::core::ffi::c_char,
    pub viewbox: RectangleInfo,
    pub affine: AffineMatrix,
    pub gravity: GravityType,
    pub fill: PixelPacket,
    pub stroke: PixelPacket,
    pub stroke_width: ::core::ffi::c_double,
    pub gradient: GradientInfo,
    pub fill_pattern: *mut Image,
    pub tile: *mut Image,
    pub stroke_pattern: *mut Image,
    pub stroke_antialias: MagickBooleanType,
    pub text_antialias: MagickBooleanType,
    pub fill_rule: FillRule,
    pub linecap: LineCap,
    pub linejoin: LineJoin,
    pub miterlimit: size_t,
    pub dash_offset: ::core::ffi::c_double,
    pub decorate: DecorationType,
    pub compose: CompositeOperator,
    pub text: *mut ::core::ffi::c_char,
    pub face: size_t,
    pub font: *mut ::core::ffi::c_char,
    pub metrics: *mut ::core::ffi::c_char,
    pub family: *mut ::core::ffi::c_char,
    pub style: StyleType,
    pub stretch: StretchType,
    pub weight: size_t,
    pub encoding: *mut ::core::ffi::c_char,
    pub pointsize: ::core::ffi::c_double,
    pub density: *mut ::core::ffi::c_char,
    pub align: AlignType,
    pub undercolor: PixelPacket,
    pub border_color: PixelPacket,
    pub server_name: *mut ::core::ffi::c_char,
    pub dash_pattern: *mut ::core::ffi::c_double,
    pub clip_mask: *mut ::core::ffi::c_char,
    pub bounds: SegmentInfo,
    pub clip_units: ClipPathUnits,
    pub opacity: Quantum,
    pub render: MagickBooleanType,
    pub element_reference: ElementReference,
    pub debug: MagickBooleanType,
    pub signature: size_t,
    pub kerning: ::core::ffi::c_double,
    pub interword_spacing: ::core::ffi::c_double,
    pub interline_spacing: ::core::ffi::c_double,
    pub direction: DirectionType,
    pub fill_opacity: ::core::ffi::c_double,
    pub stroke_opacity: ::core::ffi::c_double,
    pub clip_path: MagickBooleanType,
    pub clipping_mask: *mut Image,
    pub compliance: ComplianceType,
    pub composite_mask: *mut Image,
    pub id: *mut ::core::ffi::c_char,
    pub image_info: *mut ImageInfo,
}
pub type DrawInfo = _DrawInfo;
pub type PixelWand = _PixelWand;
pub type DrawingWand = _DrawingWand;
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
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    add_assoc_double_ex(arg, key, strlen(key), d);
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
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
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
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_resetVectorGraphics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawResetVectorGraphics((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextKerning(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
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
    (*__z).value.dval = DrawGetTextKerning((*internd).drawing_wand);
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextKerning(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut kerning: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut kerning,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextKerning((*internd).drawing_wand, kerning);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextInterwordSpacing(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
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
    (*__z).value.dval = DrawGetTextInterwordSpacing((*internd).drawing_wand);
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextInterwordSpacing(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut spacing: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut spacing,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextInterwordSpacing((*internd).drawing_wand, spacing);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextInterlineSpacing(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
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
    (*__z).value.dval = DrawGetTextInterlineSpacing((*internd).drawing_wand);
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextInterlineSpacing(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut spacing: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut spacing,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextInterlineSpacing((*internd).drawing_wand, spacing);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_circle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ox: ::core::ffi::c_double = 0.;
    let mut oy: ::core::ffi::c_double = 0.;
    let mut px: ::core::ffi::c_double = 0.;
    let mut py: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ox,
        &raw mut oy,
        &raw mut px,
        &raw mut py,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawCircle((*internd).drawing_wand, ox, oy, px, py);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_rectangle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x2,
        &raw mut y2,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawRectangle((*internd).drawing_wand, x1, y1, x2, y2);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_roundRectangle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut rx: ::core::ffi::c_double = 0.;
    let mut ry: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x2,
        &raw mut y2,
        &raw mut rx,
        &raw mut ry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawRoundRectangle((*internd).drawing_wand, x1, y1, x2, y2, rx, ry);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_ellipse(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ox: ::core::ffi::c_double = 0.;
    let mut oy: ::core::ffi::c_double = 0.;
    let mut rx: ::core::ffi::c_double = 0.;
    let mut ry: ::core::ffi::c_double = 0.;
    let mut start: ::core::ffi::c_double = 0.;
    let mut end: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ox,
        &raw mut oy,
        &raw mut rx,
        &raw mut ry,
        &raw mut start,
        &raw mut end,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawEllipse((*internd).drawing_wand, ox, oy, rx, ry, start, end);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_skewX(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut degrees: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut degrees,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSkewX((*internd).drawing_wand, degrees);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_skewY(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut degrees: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut degrees,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSkewY((*internd).drawing_wand, degrees);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_translate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawTranslate((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFillColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    color_wand = php_imagick_zval_to_pixelwand(
        param,
        IMAGICKDRAW_CLASS,
        &raw mut allocated,
    );
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    DrawSetFillColor((*internd).drawing_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut draw_info: *mut DrawInfo = ::core::ptr::null_mut::<DrawInfo>();
    let mut d_wand: *mut DrawingWand = ::core::ptr::null_mut::<DrawingWand>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    zend_spprintf(
        &raw mut buf,
        512 as size_t,
        b"%fx%f\0" as *const u8 as *const ::core::ffi::c_char,
        x,
        y,
    );
    draw_info = PeekDrawingWand((*internd).drawing_wand);
    d_wand = AcquireDrawingWand(draw_info, ::core::ptr::null_mut::<Image>());
    if php_zend_type_core::value_is_zero(DrawSetDensity(d_wand, buf) as u64) {
        _efree(buf as *mut ::core::ffi::c_void);
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Failed to SetDensity\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    _efree(buf as *mut ::core::ffi::c_void);
    draw_info = DestroyDrawInfo(draw_info);
    if php_zend_type_core::ptr_is_absent(d_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Failed to allocate new DrawingWand structure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_replace_drawingwand(internd, d_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    color_wand = php_imagick_zval_to_pixelwand(
        param,
        IMAGICKDRAW_CLASS,
        &raw mut allocated,
    );
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    DrawSetStrokeColor((*internd).drawing_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFillAlpha(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickDraw\0" as *const u8 as *const ::core::ffi::c_char,
        b"setFillAlpha\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFillOpacity((*internd).drawing_wand, opacity);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut antialias: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut antialias,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextAntialias((*internd).drawing_wand, antialias as MagickBooleanType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextEncoding(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut encoding_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut encoding,
        &raw mut encoding_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextEncoding((*internd).drawing_wand, encoding);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeAlpha(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
    zend_error(
        E_DEPRECATED,
        b"%s::%s method is deprecated and it's use should be avoided\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickDraw\0" as *const u8 as *const ::core::ffi::c_char,
        b"setStrokeAlpha\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeOpacity((*internd).drawing_wand, opacity);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeWidth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut width: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut width,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeWidth((*internd).drawing_wand, width);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFont(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
            IMAGICKDRAW_CLASS,
            b"Can not set empty font\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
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
                IMAGICKDRAW_CLASS,
                b"Unable to set font, file path expansion failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        rc = php_imagick_file_access_check(absolute);
        if rc as ::core::ffi::c_uint
            != IMAGICK_RW_OK as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_imagick_imagickdraw_rw_fail_to_exception(
                (*internd).drawing_wand,
                rc,
                absolute,
            );
            _efree(absolute as *mut ::core::ffi::c_void);
            return;
        }
        status = DrawSetFont((*internd).drawing_wand, absolute);
        _efree(absolute as *mut ::core::ffi::c_void);
    } else {
        status = DrawSetFont((*internd).drawing_wand, font);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set font\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFontFamily(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font_family: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut font_family_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut font_family,
        &raw mut font_family_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(font_family_len) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Can not set empty font family\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !php_imagick_check_font(font_family, font_family_len as ::core::ffi::c_int) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Unable to set font family; parameter not found in the list of configured fonts\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetFontFamily((*internd).drawing_wand, font_family);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set font family\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFontSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font_size: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut font_size,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFontSize((*internd).drawing_wand, font_size);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFontStyle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut style_id: zend_long = AnyStyle as ::core::ffi::c_int as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut style_id,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFontStyle((*internd).drawing_wand, style_id as StyleType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFontWeight(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut weight: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut weight,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if weight >= 100 as zend_long && weight <= 900 as zend_long {
        internd = php_imagickdraw_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        );
        DrawSetFontWeight((*internd).drawing_wand, weight as size_t);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    php_imagick_throw_exception(
        IMAGICKDRAW_CLASS,
        b"Font weight valid range is 100-900\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontStretch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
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
    (*__z).value.lval = DrawGetFontStretch((*internd).drawing_wand) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFontStretch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut stretch: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut stretch,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFontStretch((*internd).drawing_wand, stretch as StretchType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut antialias: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut antialias,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeAntialias((*internd).drawing_wand, antialias as MagickBooleanType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextAlignment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut align: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut align,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextAlignment((*internd).drawing_wand, align as AlignType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextDecoration(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut decoration: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut decoration,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextDecoration((*internd).drawing_wand, decoration as DecorationType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextUnderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    color_wand = php_imagick_zval_to_pixelwand(
        param,
        IMAGICKDRAW_CLASS,
        &raw mut allocated,
    );
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    DrawSetTextUnderColor((*internd).drawing_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setViewbox(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: zend_long = 0;
    let mut y1: zend_long = 0;
    let mut x2: zend_long = 0;
    let mut y2: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x2,
        &raw mut y2,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetViewbox(
        (*internd).drawing_wand,
        x1 as ssize_t,
        y1 as ssize_t,
        x2 as ssize_t,
        y2 as ssize_t,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFont(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    font = DrawGetFont((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(font.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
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
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontFamily(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font_family: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    font_family = DrawGetFontFamily((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(font_family.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = font_family;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(font_family.is_null()) {
            MagickRelinquishMemory(font_family as *mut ::core::ffi::c_void);
            font_family = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontSize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font_size: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    font_size = DrawGetFontSize((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = font_size;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontStyle(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut font_style: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    font_style = DrawGetFontStyle((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = font_style as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontWeight(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut weight: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    weight = DrawGetFontWeight((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = weight as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    ClearDrawingWand((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextDecoration(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut decoration: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    decoration = DrawGetTextDecoration((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = decoration as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextEncoding(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    encoding = DrawGetTextEncoding((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(encoding.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = encoding;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(encoding.is_null()) {
            MagickRelinquishMemory(encoding as *mut ::core::ffi::c_void);
            encoding = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_annotation(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut text: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut text_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dds\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut text,
        &raw mut text_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawAnnotation((*internd).drawing_wand, x, y, text);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_arc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut ex: ::core::ffi::c_double = 0.;
    let mut ey: ::core::ffi::c_double = 0.;
    let mut sd: ::core::ffi::c_double = 0.;
    let mut ed: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sx,
        &raw mut sy,
        &raw mut ex,
        &raw mut ey,
        &raw mut sd,
        &raw mut ed,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawArc((*internd).drawing_wand, sx, sy, ex, ey, sd, ed);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_matte(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut paint_method: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut paint_method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawMatte((*internd).drawing_wand, x, y, paint_method as PaintMethod);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_polygon(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut coordinate_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut coordinates: *mut PointInfo = ::core::ptr::null_mut::<PointInfo>();
    let mut num_elements: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut coordinate_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    coordinates = php_imagick_zval_to_pointinfo_array(
        coordinate_array,
        &raw mut num_elements,
    );
    if php_zend_type_core::ptr_is_absent(coordinates.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Unable to read coordinate array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPolygon((*internd).drawing_wand, num_elements as size_t, coordinates);
    _efree(coordinates as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_bezier(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut coordinate_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut coordinates: *mut PointInfo = ::core::ptr::null_mut::<PointInfo>();
    let mut num_elements: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut coordinate_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    coordinates = php_imagick_zval_to_pointinfo_array(
        coordinate_array,
        &raw mut num_elements,
    );
    if php_zend_type_core::ptr_is_absent(coordinates.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Unable to read coordinate array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawBezier((*internd).drawing_wand, num_elements as size_t, coordinates);
    _efree(coordinates as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_point(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPoint((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_line(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut ex: ::core::ffi::c_double = 0.;
    let mut ey: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut sx,
        &raw mut sy,
        &raw mut ex,
        &raw mut ey,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawLine((*internd).drawing_wand, sx, sy, ex, ey);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_clone(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut intern_return: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut tmp_wand: *mut DrawingWand = ::core::ptr::null_mut::<DrawingWand>();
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
        b"ImagickDraw\0" as *const u8 as *const ::core::ffi::c_char,
        b"clone\0" as *const u8 as *const ::core::ffi::c_char,
    );
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = CloneDrawingWand((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Failed to allocate DrawingWand structure\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, php_imagickdraw_sc_entry);
    intern_return = php_imagickdraw_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_drawingwand(intern_return, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_affine(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut affine_matrix: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pzval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut matrix_elements: [*mut ::core::ffi::c_char; 6] = [
        b"sx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"rx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ry\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"sy\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"tx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ty\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut i: ::core::ffi::c_int = 0;
    let mut value: ::core::ffi::c_double = 0.;
    let mut matrix: AffineMatrix = _AffineMatrix {
        sx: 0.,
        rx: 0.,
        ry: 0.,
        sy: 0.,
        tx: 0.,
        ty: 0.,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut affine_matrix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        pzval = zend_hash_str_find(
            if zval_get_type(affine_matrix) as ::core::ffi::c_int == IS_ARRAY {
                (*affine_matrix).value.arr as *mut _zend_array
            } else if zval_get_type(affine_matrix) as ::core::ffi::c_int == IS_OBJECT {
                (*(*(*affine_matrix).value.obj).handlers)
                    .get_properties
                    .expect(
                        "non-null function pointer",
                    )((*affine_matrix).value.obj as *mut zend_object) as *mut _zend_array
            } else {
                ::core::ptr::null_mut::<_zend_array>()
            },
            matrix_elements[i as usize],
            2 as size_t,
        ) as *mut zval;
        if (zval_get_type(pzval) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            pzval = &raw mut (*(*pzval).value.ref_0).val as *mut zval;
        }
        if php_zend_type_core::ptr_is_absent(pzval.is_null()) {
            php_imagick_throw_exception(
                IMAGICKDRAW_CLASS,
                b"AffineMatrix must contain keys: sx, rx, ry, sy, tx and ty\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        } else {
            value = zval_get_double(pzval);
            if strcmp(
                matrix_elements[i as usize],
                b"sx\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.sx = value;
            } else if strcmp(
                matrix_elements[i as usize],
                b"rx\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.rx = value;
            } else if strcmp(
                matrix_elements[i as usize],
                b"ry\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.ry = value;
            } else if strcmp(
                matrix_elements[i as usize],
                b"sy\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.sy = value;
            } else if strcmp(
                matrix_elements[i as usize],
                b"tx\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.tx = value;
            } else if strcmp(
                matrix_elements[i as usize],
                b"ty\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                matrix.ty = value;
            }
        }
        i += 1;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawAffine((*internd).drawing_wand, &raw mut matrix);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_composite(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut magick_obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut compose: zend_long = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut width: ::core::ffi::c_double = 0.;
    let mut height: ::core::ffi::c_double = 0.;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lddddO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut compose,
        &raw mut x,
        &raw mut y,
        &raw mut width,
        &raw mut height,
        &raw mut magick_obj,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object((*magick_obj).value.obj as *mut zend_object);
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawComposite(
        (*internd).drawing_wand,
        compose as CompositeOperator,
        x,
        y,
        width,
        height,
        (*intern).magick_wand,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Compositing image failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_color(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut paint_method: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ddl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
        &raw mut paint_method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawColor((*internd).drawing_wand, x, y, paint_method as PaintMethod);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_comment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut comment: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut comment_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut comment,
        &raw mut comment_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawComment((*internd).drawing_wand, comment);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getClipPath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut clip_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    clip_path = DrawGetClipPath((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(clip_path.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = clip_path;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(clip_path.is_null()) {
            MagickRelinquishMemory(clip_path as *mut ::core::ffi::c_void);
            clip_path = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getClipRule(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut clip_rule: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    clip_rule = DrawGetClipRule((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = clip_rule as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getClipUnits(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut units: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    units = DrawGetClipUnits((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = units as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFillColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = NewPixelWand();
    DrawGetFillColor((*internd).drawing_wand, tmp_wand);
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFillOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    opacity = DrawGetFillOpacity((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = opacity;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFillRule(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut fill_rule: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    fill_rule = DrawGetFillRule((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = fill_rule as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut gravity: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    gravity = DrawGetGravity((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = gravity as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawGetStrokeAntialias((*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = NewPixelWand();
    DrawGetStrokeColor((*internd).drawing_wand, tmp_wand);
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeDashArray(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut stroke_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut i: ::core::ffi::c_ulong = 0;
    let mut num_elements: size_t = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    stroke_array = DrawGetStrokeDashArray(
        (*internd).drawing_wand,
        &raw mut num_elements,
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
    while (i as size_t) < num_elements {
        add_next_index_double(return_value, *stroke_array.offset(i as isize));
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(stroke_array.is_null()) {
        MagickRelinquishMemory(stroke_array as *mut ::core::ffi::c_void);
        stroke_array = ::core::ptr::null_mut::<::core::ffi::c_double>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeDashArray(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut elements: zend_long = 0;
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut param_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent(param_array.is_null()) {
        DrawSetStrokeDashArray(
            (*internd).drawing_wand,
            0 as size_t,
            ::core::ptr::null::<::core::ffi::c_double>(),
        );
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    double_array = php_imagick_zval_to_double_array(param_array, &raw mut elements);
    if php_zend_type_core::ptr_is_absent(double_array.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Cannot read stroke dash array parameter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = DrawSetStrokeDashArray(
        (*internd).drawing_wand,
        elements as size_t,
        double_array,
    );
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set stroke dash array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    _efree(double_array as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeDashOffset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut offset: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    offset = DrawGetStrokeDashOffset((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = offset;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeLineCap(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut line_cap: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    line_cap = DrawGetStrokeLineCap((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = line_cap as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeLineJoin(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut line_join: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    line_join = DrawGetStrokeLineJoin((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = line_join as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeMiterLimit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut miter_limit: ::core::ffi::c_ulong = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    miter_limit = DrawGetStrokeMiterLimit((*internd).drawing_wand)
        as ::core::ffi::c_ulong;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = miter_limit as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    opacity = DrawGetStrokeOpacity((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = opacity;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getStrokeWidth(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut width: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    width = DrawGetStrokeWidth((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = width;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextAlignment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut align_type: ::core::ffi::c_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    align_type = DrawGetTextAlignment((*internd).drawing_wand) as ::core::ffi::c_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = align_type as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextAntialias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawGetTextAntialias((*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getVectorGraphics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut vector: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    vector = DrawGetVectorGraphics((*internd).drawing_wand);
    let mut _s: *const ::core::ffi::c_char = vector;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(vector.is_null()) {
        MagickRelinquishMemory(vector as *mut ::core::ffi::c_void);
        vector = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextUnderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = NewPixelWand();
    if php_zend_type_core::ptr_is_absent(tmp_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Failed to allocate space for new PixelWand\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    DrawGetTextUnderColor((*internd).drawing_wand, tmp_wand);
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathClose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathClose((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x2,
        &raw mut y2,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToAbsolute((*internd).drawing_wand, x1, y1, x2, y2, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x2,
        &raw mut y2,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToRelative((*internd).drawing_wand, x1, y1, x2, y2, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToQuadraticBezierAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToQuadraticBezierAbsolute((*internd).drawing_wand, x1, y1, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToQuadraticBezierRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToQuadraticBezierRelative((*internd).drawing_wand, x1, y1, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToQuadraticBezierSmoothAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToQuadraticBezierSmoothAbsolute((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToQuadraticBezierSmoothRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToQuadraticBezierSmoothRelative((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToSmoothAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToSmoothAbsolute((*internd).drawing_wand, x1, y1, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathCurveToSmoothRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x1,
        &raw mut y1,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathCurveToSmoothRelative((*internd).drawing_wand, x1, y1, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathEllipticArcAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut rx: ::core::ffi::c_double = 0.;
    let mut ry: ::core::ffi::c_double = 0.;
    let mut x_axis_rotation: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut large_arc: zend_bool = false;
    let mut sweep: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddbbdd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rx,
        &raw mut ry,
        &raw mut x_axis_rotation,
        &raw mut large_arc,
        &raw mut sweep,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathEllipticArcAbsolute(
        (*internd).drawing_wand,
        rx,
        ry,
        x_axis_rotation,
        large_arc as MagickBooleanType,
        sweep as MagickBooleanType,
        x,
        y,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathEllipticArcRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut rx: ::core::ffi::c_double = 0.;
    let mut ry: ::core::ffi::c_double = 0.;
    let mut x_axis_rotation: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut large_arc: zend_bool = false;
    let mut sweep: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dddbbdd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rx,
        &raw mut ry,
        &raw mut x_axis_rotation,
        &raw mut large_arc,
        &raw mut sweep,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathEllipticArcRelative(
        (*internd).drawing_wand,
        rx,
        ry,
        x_axis_rotation,
        large_arc as MagickBooleanType,
        sweep as MagickBooleanType,
        x,
        y,
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathFinish(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathFinish((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToAbsolute((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToRelative((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToHorizontalAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToHorizontalAbsolute((*internd).drawing_wand, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToHorizontalRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToHorizontalRelative((*internd).drawing_wand, x);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToVerticalAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToVerticalAbsolute((*internd).drawing_wand, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathLineToVerticalRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathLineToVerticalRelative((*internd).drawing_wand, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathMoveToAbsolute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathMoveToAbsolute((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathMoveToRelative(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathMoveToRelative((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pathStart(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPathStart((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_polyline(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut coordinate_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut coordinates: *mut PointInfo = ::core::ptr::null_mut::<PointInfo>();
    let mut num_elements: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut coordinate_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    coordinates = php_imagick_zval_to_pointinfo_array(
        coordinate_array,
        &raw mut num_elements,
    );
    if php_zend_type_core::ptr_is_absent(coordinates.is_null()) {
        php_imagick_throw_exception(
            IMAGICKDRAW_CLASS,
            b"Unable to read coordinate array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPolyline((*internd).drawing_wand, num_elements as size_t, coordinates);
    _efree(coordinates as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_popClipPath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPopClipPath((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_popDefs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPopDefs((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_popPattern(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawPopPattern((*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to terminate the pattern definition\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pushClipPath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut clip_mask: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut clip_mask_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut clip_mask,
        &raw mut clip_mask_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPushClipPath((*internd).drawing_wand, clip_mask);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pushDefs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPushDefs((*internd).drawing_wand);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pushPattern(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut pattern_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pattern_id_len: size_t = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut width: ::core::ffi::c_double = 0.;
    let mut height: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sdddd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern_id,
        &raw mut pattern_id_len,
        &raw mut x,
        &raw mut y,
        &raw mut width,
        &raw mut height,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawPushPattern((*internd).drawing_wand, pattern_id, x, y, width, height);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_render(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut old_locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    old_locale = php_imagick_set_locale();
    status = DrawRender((*internd).drawing_wand);
    php_imagick_restore_locale(old_locale);
    if php_zend_type_core::ptr_is_present(old_locale.is_null()) {
        _efree(old_locale as *mut ::core::ffi::c_void);
    }
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to render the drawing commands\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_rotate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut degrees: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut degrees,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawRotate((*internd).drawing_wand, degrees);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_scale(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut x,
        &raw mut y,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawScale((*internd).drawing_wand, x, y);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setClipPath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut clip_mask: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut clip_mask_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut clip_mask,
        &raw mut clip_mask_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetClipPath((*internd).drawing_wand, clip_mask);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set clipping path\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setClipRule(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut fill_rule: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_rule,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetClipRule((*internd).drawing_wand, fill_rule as FillRule);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setClipUnits(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut units: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut units,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetClipUnits((*internd).drawing_wand, units as ClipPathUnits);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFillOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut fillOpacity: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fillOpacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFillOpacity((*internd).drawing_wand, fillOpacity);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFillPatternUrl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut url_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut url,
        &raw mut url_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetFillPatternURL((*internd).drawing_wand, url);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set fill pattern URL\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setFillRule(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut fill_rule: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fill_rule,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetFillRule((*internd).drawing_wand, fill_rule as FillRule);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setGravity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetGravity((*internd).drawing_wand, gravity as GravityType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokePatternUrl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut url_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut url,
        &raw mut url_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetStrokePatternURL((*internd).drawing_wand, url);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set stroke pattern URL\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeDashOffset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut offset: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut offset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeDashOffset((*internd).drawing_wand, offset);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeLineCap(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut line_cap: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut line_cap,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeLineCap((*internd).drawing_wand, line_cap as LineCap);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeLineJoin(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut line_join: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut line_join,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeLineJoin((*internd).drawing_wand, line_join as LineJoin);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeMiterLimit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut miter_limit: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut miter_limit,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeMiterLimit((*internd).drawing_wand, miter_limit as size_t);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setStrokeOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetStrokeOpacity((*internd).drawing_wand, opacity);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setVectorGraphics(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut vector: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut vector_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut vector,
        &raw mut vector_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetVectorGraphics((*internd).drawing_wand, vector);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to set the vector graphics\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_pop(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = PopDrawingWand((*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to pop the current ImagickDraw object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_push(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = PushDrawingWand((*internd).drawing_wand);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to push the current ImagickDraw object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    opacity = DrawGetOpacity((*internd).drawing_wand);
    let mut __z: *mut zval = return_value;
    (*__z).value.dval = opacity;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setOpacity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut opacity: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut opacity,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetOpacity((*internd).drawing_wand, opacity);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getFontResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawGetFontResolution((*internd).drawing_wand, &raw mut x, &raw mut y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to push the current ImagickDraw object\0" as *const u8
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
pub unsafe extern "C" fn zim_ImagickDraw_setFontResolution(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetFontResolution((*internd).drawing_wand, x, y);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to push the current ImagickDraw object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getBorderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    tmp_wand = NewPixelWand();
    DrawGetBorderColor((*internd).drawing_wand, tmp_wand);
    object_init_ex(return_value, php_imagickpixel_sc_entry);
    internp = php_imagickpixel_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    php_imagick_replace_pixelwand(internp, tmp_wand);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setBorderColor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    color_wand = php_imagick_zval_to_pixelwand(
        param,
        IMAGICKDRAW_CLASS,
        &raw mut allocated,
    );
    if php_zend_type_core::ptr_is_absent(color_wand.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    DrawSetBorderColor((*internd).drawing_wand, color_wand);
    if allocated {
        color_wand = DestroyPixelWand(color_wand);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getTextDirection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut direction: zend_long = 0;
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    direction = DrawGetTextDirection((*internd).drawing_wand) as zend_long;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = direction;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setTextDirection(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut direction: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut direction,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    DrawSetTextDirection((*internd).drawing_wand, direction as DirectionType);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_setDensity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut density: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut density_len: size_t = 0;
    let mut status: MagickBooleanType = MagickFalse;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut density,
        &raw mut density_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    status = DrawSetDensity((*internd).drawing_wand, density);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            (*internd).drawing_wand,
            b"Unable to setdensity for ImagickDraw object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickDraw_getDensity(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internd: *mut php_imagickdraw_object = ::core::ptr::null_mut::<
        php_imagickdraw_object,
    >();
    let mut density: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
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
    internd = php_imagickdraw_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    density = DrawGetDensity((*internd).drawing_wand);
    if php_zend_type_core::ptr_is_absent(density.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = density;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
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
