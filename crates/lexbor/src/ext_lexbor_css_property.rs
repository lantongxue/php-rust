#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_mraw_calloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_str_destroy(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        destroy_obj: bool,
    ) -> *mut lexbor_str_t;
    fn lexbor_str_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lxb_css_syntax_ident_or_string_serialize(
        data: *const lxb_char_t,
        length: size_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_by_id(id: uintptr_t) -> *const lxb_css_data_t;
    fn lxb_css_value_serialize(
        type_0: lxb_css_value_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_percentage_sr(
        percent: *const lxb_css_value_percentage_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_length_sr(
        len: *const lxb_css_value_length_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_number_sr(
        number: *const lxb_css_value_number_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_integer_sr(
        integer: *const lxb_css_value_integer_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_length_percentage_sr(
        lp: *const lxb_css_value_length_percentage_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_number_length_sr(
        nl: *const lxb_css_value_number_length_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_number_percentage_sr(
        np: *const lxb_css_value_number_percentage_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_length_type_sr(
        lt: *const lxb_css_value_length_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_percentage_type_sr(
        pt: *const lxb_css_value_percentage_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_number_type_sr(
        num: *const lxb_css_value_number_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_integer_type_sr(
        num: *const lxb_css_value_integer_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_length_percentage_type_sr(
        lpt: *const lxb_css_value_length_percentage_type_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_number_length_percentage_type_sr(
        nlp: *const lxb_css_value_number_length_percentage_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_angle_sr(
        angle: *const lxb_css_value_angle_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_value_color_serialize(
        color: *const lxb_css_value_color_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_css_serialize_str_handler(
        style: *const ::core::ffi::c_void,
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        cb: lxb_css_style_serialize_f,
    ) -> lxb_status_t;
    fn lxb_css_property_state__undef(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state__custom(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_display(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_order(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_visibility(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_width(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_height(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_box_sizing(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_min_width(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_min_height(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_max_width(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_max_height(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_margin(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_margin_top(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_margin_right(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_margin_bottom(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_margin_left(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_padding(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_padding_top(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_padding_right(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_padding_bottom(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_padding_left(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_top(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_right(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_bottom(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_left(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_top_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_right_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_bottom_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_border_left_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_background_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_opacity(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_position(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_top(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_right(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_bottom(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_left(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_inset_block_start(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_inset_inline_start(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_inset_block_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_inset_inline_end(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_transform(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_align(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_align_all(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_align_last(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_justify(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_indent(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_white_space(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_tab_size(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_word_break(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_line_break(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_hyphens(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_overflow_wrap(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_word_wrap(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_word_spacing(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_letter_spacing(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_hanging_punctuation(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_font_family(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_font_weight(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_font_stretch(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_font_style(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_font_size(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_float_reference(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_float(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_clear(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_float_defer(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_float_offset(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_wrap_flow(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_wrap_through(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_direction(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_wrap(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_flow(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_grow(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_shrink(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_flex_basis(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_justify_content(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_align_items(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_align_self(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_align_content(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_z_index(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_direction(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_unicode_bidi(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_writing_mode(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_orientation(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_combine_upright(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_overflow_x(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_overflow_y(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_overflow_block(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_overflow_inline(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_overflow(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_decoration_line(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_decoration_style(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_decoration_color(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_text_decoration(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_dominant_baseline(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_vertical_align(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_baseline_source(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_alignment_baseline(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_baseline_shift(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lxb_css_property_state_line_height(
        parser: *mut lxb_css_parser_t,
        token: *const lxb_css_syntax_token_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> bool;
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_memory {
    pub objs: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub tree: *mut lexbor_mraw_t,
    pub ref_count: size_t,
}
pub type lxb_css_memory_t = lxb_css_memory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_parser {
    pub tkz: *mut lxb_css_syntax_tokenizer_t,
    pub selectors: *mut lxb_css_selectors_t,
    pub memory: *mut lxb_css_memory_t,
    pub rules_begin: *mut lxb_css_syntax_rule_t,
    pub rules_end: *mut lxb_css_syntax_rule_t,
    pub rules: *mut lxb_css_syntax_rule_t,
    pub states_begin: *mut lxb_css_parser_state_t,
    pub states_end: *mut lxb_css_parser_state_t,
    pub states: *mut lxb_css_parser_state_t,
    pub types_begin: *mut lxb_css_syntax_token_type_t,
    pub types_end: *mut lxb_css_syntax_token_type_t,
    pub types_pos: *mut lxb_css_syntax_token_type_t,
    pub token_end: lxb_css_syntax_token_t,
    pub str_0: lexbor_str_t,
    pub str_size: size_t,
    pub log: *mut lxb_css_log_t,
    pub stage: lxb_css_parser_stage_t,
    pub offset: lxb_css_syntax_declaration_offset_t,
    pub loop_0: bool,
    pub fake_null: bool,
    pub my_tkz: bool,
    pub status: lxb_status_t,
}
pub type lxb_css_syntax_declaration_offset_t = lxb_css_syntax_declaration_offset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_declaration_offset {
    pub value_begin: size_t,
    pub value_end: size_t,
    pub important_begin: size_t,
    pub important_end: size_t,
    pub end: size_t,
}
pub type lxb_css_parser_stage_t = ::core::ffi::c_uint;
pub const LXB_CSS_PARSER_END: lxb_css_parser_stage_t = 3;
pub const LXB_CSS_PARSER_STOP: lxb_css_parser_stage_t = 2;
pub const LXB_CSS_PARSER_RUN: lxb_css_parser_stage_t = 1;
pub const LXB_CSS_PARSER_CLEAN: lxb_css_parser_stage_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_t {
    pub messages: lexbor_array_obj_t,
    pub mraw: *mut lexbor_mraw_t,
    pub self_mraw: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
pub type lxb_css_syntax_token_t = lxb_css_syntax_token;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token {
    pub types: lxb_css_syntax_token_u,
    pub type_0: lxb_css_syntax_token_type_t,
    pub offset: uintptr_t,
    pub cloned: bool,
    pub next: *mut lxb_css_syntax_token_t,
}
pub type lxb_css_syntax_token_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_SYNTAX_TOKEN__LAST_ENTRY: lxb_css_syntax_token_type_t = 29;
pub const LXB_CSS_SYNTAX_TOKEN__END: lxb_css_syntax_token_type_t = 28;
pub const LXB_CSS_SYNTAX_TOKEN__TERMINATED: lxb_css_syntax_token_type_t = 28;
pub const LXB_CSS_SYNTAX_TOKEN__EOF: lxb_css_syntax_token_type_t = 27;
pub const LXB_CSS_SYNTAX_TOKEN_RC_BRACKET: lxb_css_syntax_token_type_t = 26;
pub const LXB_CSS_SYNTAX_TOKEN_LC_BRACKET: lxb_css_syntax_token_type_t = 25;
pub const LXB_CSS_SYNTAX_TOKEN_R_PARENTHESIS: lxb_css_syntax_token_type_t = 24;
pub const LXB_CSS_SYNTAX_TOKEN_L_PARENTHESIS: lxb_css_syntax_token_type_t = 23;
pub const LXB_CSS_SYNTAX_TOKEN_RS_BRACKET: lxb_css_syntax_token_type_t = 22;
pub const LXB_CSS_SYNTAX_TOKEN_LS_BRACKET: lxb_css_syntax_token_type_t = 21;
pub const LXB_CSS_SYNTAX_TOKEN_COMMA: lxb_css_syntax_token_type_t = 20;
pub const LXB_CSS_SYNTAX_TOKEN_SEMICOLON: lxb_css_syntax_token_type_t = 19;
pub const LXB_CSS_SYNTAX_TOKEN_COLON: lxb_css_syntax_token_type_t = 18;
pub const LXB_CSS_SYNTAX_TOKEN_CDC: lxb_css_syntax_token_type_t = 17;
pub const LXB_CSS_SYNTAX_TOKEN_CDO: lxb_css_syntax_token_type_t = 16;
pub const LXB_CSS_SYNTAX_TOKEN_PERCENTAGE: lxb_css_syntax_token_type_t = 15;
pub const LXB_CSS_SYNTAX_TOKEN_NUMBER: lxb_css_syntax_token_type_t = 14;
pub const LXB_CSS_SYNTAX_TOKEN_UNICODE_RANGE: lxb_css_syntax_token_type_t = 13;
pub const LXB_CSS_SYNTAX_TOKEN_DELIM: lxb_css_syntax_token_type_t = 12;
pub const LXB_CSS_SYNTAX_TOKEN_DIMENSION: lxb_css_syntax_token_type_t = 11;
pub const LXB_CSS_SYNTAX_TOKEN_WHITESPACE: lxb_css_syntax_token_type_t = 10;
pub const LXB_CSS_SYNTAX_TOKEN_COMMENT: lxb_css_syntax_token_type_t = 9;
pub const LXB_CSS_SYNTAX_TOKEN_BAD_URL: lxb_css_syntax_token_type_t = 8;
pub const LXB_CSS_SYNTAX_TOKEN_URL: lxb_css_syntax_token_type_t = 7;
pub const LXB_CSS_SYNTAX_TOKEN_BAD_STRING: lxb_css_syntax_token_type_t = 6;
pub const LXB_CSS_SYNTAX_TOKEN_STRING: lxb_css_syntax_token_type_t = 5;
pub const LXB_CSS_SYNTAX_TOKEN_HASH: lxb_css_syntax_token_type_t = 4;
pub const LXB_CSS_SYNTAX_TOKEN_AT_KEYWORD: lxb_css_syntax_token_type_t = 3;
pub const LXB_CSS_SYNTAX_TOKEN_FUNCTION: lxb_css_syntax_token_type_t = 2;
pub const LXB_CSS_SYNTAX_TOKEN_IDENT: lxb_css_syntax_token_type_t = 1;
pub const LXB_CSS_SYNTAX_TOKEN_UNDEF: lxb_css_syntax_token_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union lxb_css_syntax_token_u {
    pub base: lxb_css_syntax_token_base_t,
    pub comment: lxb_css_syntax_token_comment_t,
    pub number: lxb_css_syntax_token_number_t,
    pub dimension: lxb_css_syntax_token_dimension_t,
    pub percentage: lxb_css_syntax_token_percentage_t,
    pub hash: lxb_css_syntax_token_hash_t,
    pub string: lxb_css_syntax_token_string_t,
    pub bad_string: lxb_css_syntax_token_bad_string_t,
    pub delim: lxb_css_syntax_token_delim_t,
    pub unicode_range: lxb_css_syntax_token_unicode_range_t,
    pub lparenthesis: lxb_css_syntax_token_l_parenthesis_t,
    pub rparenthesis: lxb_css_syntax_token_r_parenthesis_t,
    pub cdc: lxb_css_syntax_token_cdc_t,
    pub function: lxb_css_syntax_token_function_t,
    pub ident: lxb_css_syntax_token_ident_t,
    pub url: lxb_css_syntax_token_url_t,
    pub bad_url: lxb_css_syntax_token_bad_url_t,
    pub at_keyword: lxb_css_syntax_token_at_keyword_t,
    pub whitespace: lxb_css_syntax_token_whitespace_t,
    pub terminated: lxb_css_syntax_token_terminated_t,
}
pub type lxb_css_syntax_token_terminated_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_base_t = lxb_css_syntax_token_base;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_base {
    pub begin: *const lxb_char_t,
    pub length: size_t,
    pub user_id: uintptr_t,
}
pub type lxb_css_syntax_token_whitespace_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_string_t = lxb_css_syntax_token_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_string {
    pub base: lxb_css_syntax_token_base_t,
    pub data: *const lxb_char_t,
    pub length: size_t,
}
pub type lxb_css_syntax_token_at_keyword_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_bad_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_url_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_ident_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_function_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_cdc_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_r_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_l_parenthesis_t = lxb_css_syntax_token_base_t;
pub type lxb_css_syntax_token_unicode_range_t = lxb_css_syntax_token_unicode_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_unicode_range {
    pub base: lxb_css_syntax_token_base_t,
    pub start: lxb_codepoint_t,
    pub end: lxb_codepoint_t,
}
pub type lxb_css_syntax_token_delim_t = lxb_css_syntax_token_delim;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_delim {
    pub base: lxb_css_syntax_token_base_t,
    pub character: lxb_codepoint_t,
}
pub type lxb_css_syntax_token_bad_string_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_hash_t = lxb_css_syntax_token_string_t;
pub type lxb_css_syntax_token_percentage_t = lxb_css_syntax_token_number_t;
pub type lxb_css_syntax_token_number_t = lxb_css_syntax_token_number;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_number {
    pub base: lxb_css_syntax_token_base_t,
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub have_sign: bool,
}
pub type lxb_css_syntax_token_dimension_t = lxb_css_syntax_token_dimension;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_token_dimension {
    pub num: lxb_css_syntax_token_number_t,
    pub str_0: lxb_css_syntax_token_string_t,
}
pub type lxb_css_syntax_token_comment_t = lxb_css_syntax_token_string_t;
pub type lxb_css_parser_state_t = lxb_css_parser_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_parser_state {
    pub state: lxb_css_parser_state_f,
    pub context: *mut ::core::ffi::c_void,
    pub root: bool,
}
pub type lxb_css_parser_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
pub type lxb_css_parser_t = lxb_css_parser;
pub type lxb_css_syntax_rule_t = lxb_css_syntax_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_rule {
    pub phase: lxb_css_syntax_state_f,
    pub state: lxb_css_parser_state_f,
    pub back: lxb_css_syntax_state_f,
    pub back_state: lxb_css_parser_state_f,
    pub context: *mut ::core::ffi::c_void,
    pub context_old: *mut ::core::ffi::c_void,
    pub returned: *mut ::core::ffi::c_void,
    pub cbx: C2RustUnnamed_0,
    pub offset: size_t,
    pub deep: size_t,
    pub begin: size_t,
    pub block_end: lxb_css_syntax_token_type_t,
    pub nested: bool,
    pub skip_consume: bool,
    pub important: bool,
    pub failed: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub cb: *const lxb_css_syntax_cb_base_t,
    pub list_rules: *const lxb_css_syntax_cb_list_rules_t,
    pub at_rule: *const lxb_css_syntax_cb_at_rule_t,
    pub qualified_rule: *const lxb_css_syntax_cb_qualified_rule_t,
    pub components: *const lxb_css_syntax_cb_components_t,
    pub declarations: *const lxb_css_syntax_cb_declarations_t,
    pub func: *const lxb_css_syntax_cb_function_t,
    pub block: *const lxb_css_syntax_cb_block_t,
    pub pipe: *const lxb_css_syntax_cb_pipe_t,
    pub user: *mut ::core::ffi::c_void,
}
pub type lxb_css_syntax_cb_pipe_t = lxb_css_syntax_cb_pipe;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_pipe {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_base_t = lxb_css_syntax_cb_base;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_base {
    pub failed: lxb_css_parser_state_f,
    pub end: lxb_css_syntax_cb_done_f,
}
pub type lxb_css_syntax_cb_done_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> lxb_status_t,
>;
pub type lxb_css_syntax_cb_block_t = lxb_css_syntax_cb_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_block {
    pub cb: lxb_css_syntax_cb_base_t,
    pub next: lxb_css_parser_state_f,
    pub at_rule: lxb_css_syntax_begin_at_rule_f,
    pub declarations: lxb_css_syntax_begin_declarations_f,
    pub qualified_rule: lxb_css_syntax_begin_qualified_rule_f,
}
pub type lxb_css_syntax_begin_qualified_rule_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_qualified_rule_t,
>;
pub type lxb_css_syntax_cb_qualified_rule_t = lxb_css_syntax_cb_qualified_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_qualified_rule {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
    pub prelude_end: lxb_css_syntax_cb_done_f,
    pub block: lxb_css_syntax_begin_block_f,
}
pub type lxb_css_syntax_begin_block_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_block_t,
>;
pub type lxb_css_syntax_begin_declarations_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_declarations_t,
>;
pub type lxb_css_syntax_cb_declarations_t = lxb_css_syntax_cb_declarations;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_declarations {
    pub cb: lxb_css_syntax_cb_base_t,
    pub name: lxb_css_syntax_declaration_name_f,
    pub end: lxb_css_syntax_declaration_end_f,
}
pub type lxb_css_syntax_declaration_end_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        *const lxb_css_syntax_token_t,
        *mut lxb_css_syntax_declaration_offset_t,
        bool,
        bool,
    ) -> lxb_status_t,
>;
pub type lxb_css_syntax_declaration_name_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> lxb_css_parser_state_f,
>;
pub type lxb_css_syntax_begin_at_rule_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut ::core::ffi::c_void,
        *mut *mut ::core::ffi::c_void,
    ) -> *const lxb_css_syntax_cb_at_rule_t,
>;
pub type lxb_css_syntax_cb_at_rule_t = lxb_css_syntax_cb_at_rule;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_at_rule {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
    pub prelude_end: lxb_css_syntax_cb_done_f,
    pub block: lxb_css_syntax_begin_block_f,
}
pub type lxb_css_syntax_cb_function_t = lxb_css_syntax_cb_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_function {
    pub cb: lxb_css_syntax_cb_base_t,
    pub value: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_components_t = lxb_css_syntax_cb_components;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_components {
    pub cb: lxb_css_syntax_cb_base_t,
    pub prelude: lxb_css_parser_state_f,
}
pub type lxb_css_syntax_cb_list_rules_t = lxb_css_syntax_cb_list_rules;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_cb_list_rules {
    pub cb: lxb_css_syntax_cb_base_t,
    pub next: lxb_css_parser_state_f,
    pub at_rule: lxb_css_syntax_begin_at_rule_f,
    pub qualified_rule: lxb_css_syntax_begin_qualified_rule_f,
}
pub type lxb_css_syntax_state_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_parser_t,
        *const lxb_css_syntax_token_t,
        *mut lxb_css_syntax_rule_t,
    ) -> *const lxb_css_syntax_token_t,
>;
pub type lxb_css_selectors_t = lxb_css_selectors;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selectors {
    pub list: *mut lxb_css_selector_list_t,
    pub list_last: *mut lxb_css_selector_list_t,
    pub parent: *mut lxb_css_selector_t,
    pub combinator: lxb_css_selector_combinator_t,
    pub comb_default: lxb_css_selector_combinator_t,
    pub error: uintptr_t,
    pub status: bool,
    pub err_in_function: bool,
    pub failed: bool,
}
pub type lxb_css_selector_combinator_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_COMBINATOR__LAST_ENTRY: lxb_css_selector_combinator_t = 6;
pub const LXB_CSS_SELECTOR_COMBINATOR_CELL: lxb_css_selector_combinator_t = 5;
pub const LXB_CSS_SELECTOR_COMBINATOR_FOLLOWING: lxb_css_selector_combinator_t = 4;
pub const LXB_CSS_SELECTOR_COMBINATOR_SIBLING: lxb_css_selector_combinator_t = 3;
pub const LXB_CSS_SELECTOR_COMBINATOR_CHILD: lxb_css_selector_combinator_t = 2;
pub const LXB_CSS_SELECTOR_COMBINATOR_CLOSE: lxb_css_selector_combinator_t = 1;
pub const LXB_CSS_SELECTOR_COMBINATOR_DESCENDANT: lxb_css_selector_combinator_t = 0;
pub type lxb_css_selector_t = lxb_css_selector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector {
    pub type_0: lxb_css_selector_type_t,
    pub combinator: lxb_css_selector_combinator_t,
    pub name: lexbor_str_t,
    pub ns: lexbor_str_t,
    pub u: lxb_css_selector_u,
    pub next: *mut lxb_css_selector_t,
    pub prev: *mut lxb_css_selector_t,
    pub list: *mut lxb_css_selector_list_t,
}
pub type lxb_css_selector_list_t = lxb_css_selector_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_list {
    pub first: *mut lxb_css_selector_t,
    pub last: *mut lxb_css_selector_t,
    pub parent: *mut lxb_css_selector_t,
    pub next: *mut lxb_css_selector_list_t,
    pub prev: *mut lxb_css_selector_list_t,
    pub memory: *mut lxb_css_memory_t,
    pub specificity: lxb_css_selector_specificity_t,
}
pub type lxb_css_selector_specificity_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union lxb_css_selector_u {
    pub attribute: lxb_css_selector_attribute_t,
    pub pseudo: lxb_css_selector_pseudo_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_pseudo_t {
    pub type_0: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_selector_attribute_t {
    pub match_0: lxb_css_selector_match_t,
    pub modifier: lxb_css_selector_modifier_t,
    pub value: lexbor_str_t,
}
pub type lxb_css_selector_modifier_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MODIFIER__LAST_ENTRY: lxb_css_selector_modifier_t = 3;
pub const LXB_CSS_SELECTOR_MODIFIER_S: lxb_css_selector_modifier_t = 2;
pub const LXB_CSS_SELECTOR_MODIFIER_I: lxb_css_selector_modifier_t = 1;
pub const LXB_CSS_SELECTOR_MODIFIER_UNSET: lxb_css_selector_modifier_t = 0;
pub type lxb_css_selector_match_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_MATCH__LAST_ENTRY: lxb_css_selector_match_t = 6;
pub const LXB_CSS_SELECTOR_MATCH_SUBSTRING: lxb_css_selector_match_t = 5;
pub const LXB_CSS_SELECTOR_MATCH_SUFFIX: lxb_css_selector_match_t = 4;
pub const LXB_CSS_SELECTOR_MATCH_PREFIX: lxb_css_selector_match_t = 3;
pub const LXB_CSS_SELECTOR_MATCH_DASH: lxb_css_selector_match_t = 2;
pub const LXB_CSS_SELECTOR_MATCH_INCLUDE: lxb_css_selector_match_t = 1;
pub const LXB_CSS_SELECTOR_MATCH_EQUAL: lxb_css_selector_match_t = 0;
pub type lxb_css_selector_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_SELECTOR_TYPE__LAST_ENTRY: lxb_css_selector_type_t = 10;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT_FUNCTION: lxb_css_selector_type_t = 9;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_ELEMENT: lxb_css_selector_type_t = 8;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS_FUNCTION: lxb_css_selector_type_t = 7;
pub const LXB_CSS_SELECTOR_TYPE_PSEUDO_CLASS: lxb_css_selector_type_t = 6;
pub const LXB_CSS_SELECTOR_TYPE_ATTRIBUTE: lxb_css_selector_type_t = 5;
pub const LXB_CSS_SELECTOR_TYPE_CLASS: lxb_css_selector_type_t = 4;
pub const LXB_CSS_SELECTOR_TYPE_ID: lxb_css_selector_type_t = 3;
pub const LXB_CSS_SELECTOR_TYPE_ELEMENT: lxb_css_selector_type_t = 2;
pub const LXB_CSS_SELECTOR_TYPE_ANY: lxb_css_selector_type_t = 1;
pub const LXB_CSS_SELECTOR_TYPE__UNDEF: lxb_css_selector_type_t = 0;
pub type lxb_css_syntax_tokenizer_t = lxb_css_syntax_tokenizer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_syntax_tokenizer {
    pub tokens: *mut lexbor_dobject_t,
    pub parse_errors: *mut lexbor_array_obj_t,
    pub mraw: *mut lexbor_mraw_t,
    pub first: *mut lxb_css_syntax_token_t,
    pub last: *mut lxb_css_syntax_token_t,
    pub in_begin: *const lxb_char_t,
    pub in_end: *const lxb_char_t,
    pub in_p: *const lxb_char_t,
    pub start: *mut lxb_char_t,
    pub pos: *mut lxb_char_t,
    pub end: *const lxb_char_t,
    pub offset: size_t,
    pub opt: ::core::ffi::c_uint,
    pub status: lxb_status_t,
    pub with_comment: bool,
    pub with_unicode_range: bool,
}
pub type lxb_css_style_create_f = Option<
    unsafe extern "C" fn(*mut lxb_css_memory_t) -> *mut ::core::ffi::c_void,
>;
pub type lxb_css_style_serialize_f = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        lexbor_serialize_cb_f,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
pub type lxb_css_style_destroy_f = Option<
    unsafe extern "C" fn(
        *mut lxb_css_memory_t,
        *mut ::core::ffi::c_void,
        bool,
    ) -> *mut ::core::ffi::c_void,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_t {
    pub line: lxb_css_property_text_decoration_line_t,
    pub style: lxb_css_property_text_decoration_style_t,
    pub color: lxb_css_property_text_decoration_color_t,
}
pub type lxb_css_value_color_t = lxb_css_property_text_decoration_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_color_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub hex: lxb_css_value_color_hex_t,
    pub rgb: lxb_css_value_color_rgba_t,
    pub hsl: lxb_css_value_color_hsla_t,
    pub hwb: lxb_css_value_color_hsla_t,
    pub lab: lxb_css_value_color_lab_t,
    pub lch: lxb_css_value_color_lch_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lch_t {
    pub l: lxb_css_value_number_percentage_t,
    pub c: lxb_css_value_number_percentage_t,
    pub h: lxb_css_value_hue_t,
    pub a: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_number_percentage_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub number: lxb_css_value_number_t,
    pub percentage: lxb_css_value_percentage_t,
}
pub type lxb_css_value_number_t = lxb_css_value_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
}
pub type lxb_css_value_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_hue_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub number: lxb_css_value_number_t,
    pub angle: lxb_css_value_angle_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_angle_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_angle_t,
}
pub type lxb_css_unit_angle_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_ANGLE__LAST_ENTRY: lxb_css_unit_angle_t = 26;
pub const LXB_CSS_UNIT_TURN: lxb_css_unit_angle_t = 25;
pub const LXB_CSS_UNIT_RAD: lxb_css_unit_angle_t = 24;
pub const LXB_CSS_UNIT_GRAD: lxb_css_unit_angle_t = 23;
pub const LXB_CSS_UNIT_DEG: lxb_css_unit_angle_t = 22;
pub const LXB_CSS_UNIT_ANGLE__BEGIN: lxb_css_unit_angle_t = 22;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_lab_t {
    pub l: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub alpha: lxb_css_value_number_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hsla_t {
    pub h: lxb_css_value_hue_t,
    pub s: lxb_css_value_percentage_type_t,
    pub l: lxb_css_value_percentage_type_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_percentage_type_t {
    pub type_0: lxb_css_value_type_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_rgba_t {
    pub r: lxb_css_value_number_percentage_t,
    pub g: lxb_css_value_number_percentage_t,
    pub b: lxb_css_value_number_percentage_t,
    pub a: lxb_css_value_number_percentage_t,
    pub old: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_t {
    pub rgba: lxb_css_value_color_hex_rgba_t,
    pub type_0: lxb_css_value_color_hex_type_t,
}
pub type lxb_css_value_color_hex_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_8: lxb_css_value_color_hex_type_t = 3;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_6: lxb_css_value_color_hex_type_t = 2;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_4: lxb_css_value_color_hex_type_t = 1;
pub const LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3: lxb_css_value_color_hex_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_color_hex_rgba_t {
    pub r: uint8_t,
    pub g: uint8_t,
    pub b: uint8_t,
    pub a: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_style_t {
    pub type_0: lxb_css_text_decoration_style_type_t,
}
pub type lxb_css_text_decoration_style_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_decoration_line_t {
    pub type_0: lxb_css_text_decoration_line_type_t,
    pub underline: lxb_css_text_decoration_line_type_t,
    pub overline: lxb_css_text_decoration_line_type_t,
    pub line_through: lxb_css_text_decoration_line_type_t,
    pub blink: lxb_css_text_decoration_line_type_t,
}
pub type lxb_css_text_decoration_line_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_overflow_t {
    pub type_0: lxb_css_text_overflow_type_t,
}
pub type lxb_css_text_overflow_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_inline_t {
    pub type_0: lxb_css_overflow_inline_type_t,
}
pub type lxb_css_overflow_inline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_block_t {
    pub type_0: lxb_css_overflow_block_type_t,
}
pub type lxb_css_overflow_block_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_y_t {
    pub type_0: lxb_css_overflow_y_type_t,
}
pub type lxb_css_overflow_y_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_x_t {
    pub type_0: lxb_css_overflow_x_type_t,
}
pub type lxb_css_overflow_x_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_combine_upright_t {
    pub type_0: lxb_css_text_combine_upright_type_t,
    pub digits: lxb_css_value_integer_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_integer_t {
    pub num: ::core::ffi::c_long,
}
pub type lxb_css_text_combine_upright_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_orientation_t {
    pub type_0: lxb_css_text_orientation_type_t,
}
pub type lxb_css_text_orientation_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_writing_mode_t {
    pub type_0: lxb_css_writing_mode_type_t,
}
pub type lxb_css_writing_mode_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_unicode_bidi_t {
    pub type_0: lxb_css_unicode_bidi_type_t,
}
pub type lxb_css_unicode_bidi_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_direction_t {
    pub type_0: lxb_css_direction_type_t,
}
pub type lxb_css_direction_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_integer_type_t = lxb_css_property_z_index_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_z_index_t {
    pub type_0: lxb_css_value_type_t,
    pub integer: lxb_css_value_integer_t,
}
pub type lxb_css_value_number_length_percentage_t = lxb_css_property_line_height_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_line_height_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_t {
    pub num: ::core::ffi::c_double,
    pub is_float: bool,
    pub unit: lxb_css_unit_t,
}
pub type lxb_css_unit_t = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT__LAST_ENTRY: lxb_css_unit_t = 34;
pub const LXB_CSS_UNIT__UNDEF: lxb_css_unit_t = 0;
pub type lxb_css_value_length_percentage_t = lxb_css_property_baseline_shift_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_baseline_shift_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub length: lxb_css_value_length_t,
    pub percentage: lxb_css_value_percentage_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_alignment_baseline_t {
    pub type_0: lxb_css_alignment_baseline_type_t,
}
pub type lxb_css_alignment_baseline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_baseline_source_t {
    pub type_0: lxb_css_baseline_source_type_t,
}
pub type lxb_css_baseline_source_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_vertical_align_t {
    pub type_0: lxb_css_vertical_align_type_t,
    pub alignment: lxb_css_property_alignment_baseline_t,
    pub shift: lxb_css_property_baseline_shift_t,
}
pub type lxb_css_vertical_align_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_dominant_baseline_t {
    pub type_0: lxb_css_dominant_baseline_type_t,
}
pub type lxb_css_dominant_baseline_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_content_t {
    pub type_0: lxb_css_align_content_type_t,
}
pub type lxb_css_align_content_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_self_t {
    pub type_0: lxb_css_align_self_type_t,
}
pub type lxb_css_align_self_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_align_items_t {
    pub type_0: lxb_css_align_items_type_t,
}
pub type lxb_css_align_items_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_justify_content_t {
    pub type_0: lxb_css_justify_content_type_t,
}
pub type lxb_css_justify_content_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_flex_basis_t = lxb_css_property_width_t;
pub type lxb_css_property_width_t = lxb_css_value_length_percentage_t;
pub type lxb_css_value_number_type_t = lxb_css_property_flex_shrink_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_shrink_t {
    pub type_0: lxb_css_value_type_t,
    pub number: lxb_css_value_number_t,
}
pub type lxb_css_property_flex_grow_t = lxb_css_value_number_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_t {
    pub type_0: lxb_css_flex_type_t,
    pub grow: lxb_css_property_flex_grow_t,
    pub shrink: lxb_css_property_flex_shrink_t,
    pub basis: lxb_css_property_flex_basis_t,
}
pub type lxb_css_flex_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_flow_t {
    pub type_direction: lxb_css_flex_direction_type_t,
    pub wrap: lxb_css_flex_wrap_type_t,
}
pub type lxb_css_flex_wrap_type_t = ::core::ffi::c_uint;
pub type lxb_css_flex_direction_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_wrap_t {
    pub type_0: lxb_css_flex_wrap_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_flex_direction_t {
    pub type_0: lxb_css_flex_direction_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_wrap_through_t {
    pub type_0: lxb_css_wrap_through_type_t,
}
pub type lxb_css_wrap_through_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_wrap_flow_t {
    pub type_0: lxb_css_wrap_flow_type_t,
}
pub type lxb_css_wrap_flow_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_float_offset_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_float_defer_t = lxb_css_value_integer_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_clear_t {
    pub type_0: lxb_css_clear_type_t,
}
pub type lxb_css_clear_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_float_t {
    pub type_0: lxb_css_float_type_t,
    pub length: lxb_css_value_length_type_t,
    pub snap_type: lxb_css_float_type_t,
}
pub type lxb_css_float_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_value_length_type_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_float_reference_t {
    pub type_0: lxb_css_float_reference_type_t,
}
pub type lxb_css_float_reference_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_length_percentage_type_t = lxb_css_property_font_size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_size_t {
    pub type_0: lxb_css_value_type_t,
    pub length: lxb_css_value_length_percentage_t,
}
pub type lxb_css_value_angle_type_t = lxb_css_property_font_style_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_style_t {
    pub type_0: lxb_css_value_type_t,
    pub angle: lxb_css_value_angle_t,
}
pub type lxb_css_property_font_stretch_t = lxb_css_value_percentage_type_t;
pub type lxb_css_property_font_weight_t = lxb_css_value_number_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_font_family_t {
    pub first: *mut lxb_css_property_family_name_t,
    pub last: *mut lxb_css_property_family_name_t,
    pub count: size_t,
}
pub type lxb_css_property_family_name_t = lxb_css_property_family_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_family_name {
    pub generic: bool,
    pub u: C2RustUnnamed_6,
    pub next: *mut lxb_css_property_family_name_t,
    pub prev: *mut lxb_css_property_family_name_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub type_0: lxb_css_font_family_type_t,
    pub str_0: lexbor_str_t,
}
pub type lxb_css_font_family_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_hanging_punctuation_t {
    pub type_first: lxb_css_hanging_punctuation_type_t,
    pub force_allow: lxb_css_hanging_punctuation_type_t,
    pub last: lxb_css_hanging_punctuation_type_t,
}
pub type lxb_css_hanging_punctuation_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_letter_spacing_t = lxb_css_value_length_type_t;
pub type lxb_css_property_word_spacing_t = lxb_css_value_length_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_word_wrap_t {
    pub type_0: lxb_css_word_wrap_type_t,
}
pub type lxb_css_word_wrap_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_overflow_wrap_t {
    pub type_0: lxb_css_overflow_wrap_type_t,
}
pub type lxb_css_overflow_wrap_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_hyphens_t {
    pub type_0: lxb_css_hyphens_type_t,
}
pub type lxb_css_hyphens_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_line_break_t {
    pub type_0: lxb_css_line_break_type_t,
}
pub type lxb_css_line_break_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_word_break_t {
    pub type_0: lxb_css_word_break_type_t,
}
pub type lxb_css_word_break_type_t = ::core::ffi::c_uint;
pub type lxb_css_value_number_length_t = lxb_css_property_tab_size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_tab_size_t {
    pub type_0: lxb_css_value_type_t,
    pub u: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub number: lxb_css_value_number_t,
    pub length: lxb_css_value_length_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_white_space_t {
    pub type_0: lxb_css_white_space_type_t,
}
pub type lxb_css_white_space_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_indent_t {
    pub length: lxb_css_value_length_percentage_t,
    pub type_0: lxb_css_text_indent_type_t,
    pub hanging: lxb_css_text_indent_type_t,
    pub each_line: lxb_css_text_indent_type_t,
}
pub type lxb_css_text_indent_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_justify_t {
    pub type_0: lxb_css_text_justify_type_t,
}
pub type lxb_css_text_justify_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_last_t {
    pub type_0: lxb_css_text_align_last_type_t,
}
pub type lxb_css_text_align_last_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_all_t {
    pub type_0: lxb_css_text_align_all_type_t,
}
pub type lxb_css_text_align_all_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_align_t {
    pub type_0: lxb_css_text_align_type_t,
}
pub type lxb_css_text_align_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_text_transform_t {
    pub type_case: lxb_css_text_transform_type_t,
    pub full_width: lxb_css_text_transform_type_t,
    pub full_size_kana: lxb_css_text_transform_type_t,
}
pub type lxb_css_text_transform_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_inset_inline_end_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_block_end_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_inline_start_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_inset_block_start_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_position_t {
    pub type_0: lxb_css_position_type_t,
}
pub type lxb_css_position_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_opacity_t = lxb_css_value_number_percentage_t;
pub type lxb_css_property_color_t = lxb_css_value_color_t;
pub type lxb_css_property_background_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_left_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_bottom_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_right_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_top_color_t = lxb_css_value_color_t;
pub type lxb_css_property_border_t = lxb_css_property_border_left_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_border_left_t {
    pub style: lxb_css_value_type_t,
    pub width: lxb_css_value_length_type_t,
    pub color: lxb_css_value_color_t,
}
pub type lxb_css_property_border_bottom_t = lxb_css_property_border_t;
pub type lxb_css_property_border_right_t = lxb_css_property_border_t;
pub type lxb_css_property_border_top_t = lxb_css_property_border_t;
pub type lxb_css_property_padding_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_padding_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_padding_t {
    pub top: lxb_css_property_padding_top_t,
    pub right: lxb_css_property_padding_right_t,
    pub bottom: lxb_css_property_padding_bottom_t,
    pub left: lxb_css_property_padding_left_t,
}
pub type lxb_css_property_margin_left_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_bottom_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_right_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_margin_top_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_margin_t {
    pub top: lxb_css_property_margin_top_t,
    pub right: lxb_css_property_margin_right_t,
    pub bottom: lxb_css_property_margin_bottom_t,
    pub left: lxb_css_property_margin_left_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_box_sizing_t {
    pub type_0: lxb_css_box_sizing_type_t,
}
pub type lxb_css_box_sizing_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_height_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_visibility_t {
    pub type_0: lxb_css_visibility_type_t,
}
pub type lxb_css_visibility_type_t = ::core::ffi::c_uint;
pub type lxb_css_property_order_t = lxb_css_value_integer_type_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property_display_t {
    pub a: lxb_css_display_type_t,
    pub b: lxb_css_display_type_t,
    pub c: lxb_css_display_type_t,
}
pub type lxb_css_display_type_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property__custom_t {
    pub name: lexbor_str_t,
    pub value: lexbor_str_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_property__undef_t {
    pub type_0: lxb_css_property_type_t,
    pub value: lexbor_str_t,
}
pub type lxb_css_property_type_t = uintptr_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_entry_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
    pub state: lxb_css_parser_state_f,
    pub create: lxb_css_style_create_f,
    pub destroy: lxb_css_style_destroy_f,
    pub serialize: lxb_css_style_serialize_f,
    pub initial: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
}
pub type C2RustUnnamed_8 = ::core::ffi::c_uint;
pub const LXB_CSS_VALUE__LAST_ENTRY: C2RustUnnamed_8 = 373;
pub const LXB_CSS_VALUE_SIDEWAYS_LR: C2RustUnnamed_8 = 372;
pub const LXB_CSS_VALUE_SIDEWAYS_RL: C2RustUnnamed_8 = 371;
pub const LXB_CSS_VALUE_VERTICAL_LR: C2RustUnnamed_8 = 370;
pub const LXB_CSS_VALUE_VERTICAL_RL: C2RustUnnamed_8 = 369;
pub const LXB_CSS_VALUE_HORIZONTAL_TB: C2RustUnnamed_8 = 368;
pub const LXB_CSS_VALUE_CLEAR: C2RustUnnamed_8 = 367;
pub const LXB_CSS_VALUE_MAXIMUM: C2RustUnnamed_8 = 366;
pub const LXB_CSS_VALUE_MINIMUM: C2RustUnnamed_8 = 365;
pub const LXB_CSS_VALUE_BOTH: C2RustUnnamed_8 = 364;
pub const LXB_CSS_VALUE_BREAK_ALL: C2RustUnnamed_8 = 363;
pub const LXB_CSS_VALUE_KEEP_ALL: C2RustUnnamed_8 = 362;
pub const LXB_CSS_VALUE_PRE_LINE: C2RustUnnamed_8 = 361;
pub const LXB_CSS_VALUE_BREAK_SPACES: C2RustUnnamed_8 = 360;
pub const LXB_CSS_VALUE_PRE_WRAP: C2RustUnnamed_8 = 359;
pub const LXB_CSS_VALUE_PRE: C2RustUnnamed_8 = 358;
pub const LXB_CSS_VALUE_COLLAPSE: C2RustUnnamed_8 = 357;
pub const LXB_CSS_VALUE_PLAINTEXT: C2RustUnnamed_8 = 356;
pub const LXB_CSS_VALUE_ISOLATE_OVERRIDE: C2RustUnnamed_8 = 355;
pub const LXB_CSS_VALUE_BIDI_OVERRIDE: C2RustUnnamed_8 = 354;
pub const LXB_CSS_VALUE_ISOLATE: C2RustUnnamed_8 = 353;
pub const LXB_CSS_VALUE_EMBED: C2RustUnnamed_8 = 352;
pub const LXB_CSS_VALUE_FULL_SIZE_KANA: C2RustUnnamed_8 = 351;
pub const LXB_CSS_VALUE_FULL_WIDTH: C2RustUnnamed_8 = 350;
pub const LXB_CSS_VALUE_LOWERCASE: C2RustUnnamed_8 = 349;
pub const LXB_CSS_VALUE_UPPERCASE: C2RustUnnamed_8 = 348;
pub const LXB_CSS_VALUE_CAPITALIZE: C2RustUnnamed_8 = 347;
pub const LXB_CSS_VALUE_ELLIPSIS: C2RustUnnamed_8 = 346;
pub const LXB_CSS_VALUE_SIDEWAYS: C2RustUnnamed_8 = 345;
pub const LXB_CSS_VALUE_UPRIGHT: C2RustUnnamed_8 = 344;
pub const LXB_CSS_VALUE_MIXED: C2RustUnnamed_8 = 343;
pub const LXB_CSS_VALUE_INTER_CHARACTER: C2RustUnnamed_8 = 342;
pub const LXB_CSS_VALUE_INTER_WORD: C2RustUnnamed_8 = 341;
pub const LXB_CSS_VALUE_EACH_LINE: C2RustUnnamed_8 = 340;
pub const LXB_CSS_VALUE_WAVY: C2RustUnnamed_8 = 339;
pub const LXB_CSS_VALUE_BLINK: C2RustUnnamed_8 = 338;
pub const LXB_CSS_VALUE_LINE_THROUGH: C2RustUnnamed_8 = 337;
pub const LXB_CSS_VALUE_OVERLINE: C2RustUnnamed_8 = 336;
pub const LXB_CSS_VALUE_UNDERLINE: C2RustUnnamed_8 = 335;
pub const LXB_CSS_VALUE_DIGITS: C2RustUnnamed_8 = 334;
pub const LXB_CSS_VALUE_ALL: C2RustUnnamed_8 = 333;
pub const LXB_CSS_VALUE_JUSTIFY_ALL: C2RustUnnamed_8 = 332;
pub const LXB_CSS_VALUE_MATCH_PARENT: C2RustUnnamed_8 = 331;
pub const LXB_CSS_VALUE_JUSTIFY: C2RustUnnamed_8 = 330;
pub const LXB_CSS_VALUE_FIXED: C2RustUnnamed_8 = 329;
pub const LXB_CSS_VALUE_STICKY: C2RustUnnamed_8 = 328;
pub const LXB_CSS_VALUE_ABSOLUTE: C2RustUnnamed_8 = 327;
pub const LXB_CSS_VALUE_RELATIVE: C2RustUnnamed_8 = 326;
pub const LXB_CSS_VALUE_STATIC: C2RustUnnamed_8 = 325;
pub const LXB_CSS_VALUE_BREAK_WORD: C2RustUnnamed_8 = 324;
pub const LXB_CSS_VALUE_SCROLL: C2RustUnnamed_8 = 323;
pub const LXB_CSS_VALUE_CLIP: C2RustUnnamed_8 = 322;
pub const LXB_CSS_VALUE_VISIBLE: C2RustUnnamed_8 = 321;
pub const LXB_CSS_VALUE_ANYWHERE: C2RustUnnamed_8 = 320;
pub const LXB_CSS_VALUE_STRICT: C2RustUnnamed_8 = 319;
pub const LXB_CSS_VALUE_LOOSE: C2RustUnnamed_8 = 318;
pub const LXB_CSS_VALUE_MANUAL: C2RustUnnamed_8 = 317;
pub const LXB_CSS_VALUE__ANGLE: C2RustUnnamed_8 = 316;
pub const LXB_CSS_VALUE_MAX_CONTENT: C2RustUnnamed_8 = 315;
pub const LXB_CSS_VALUE_MIN_CONTENT: C2RustUnnamed_8 = 314;
pub const LXB_CSS_VALUE_ALLOW_END: C2RustUnnamed_8 = 313;
pub const LXB_CSS_VALUE_FORCE_END: C2RustUnnamed_8 = 312;
pub const LXB_CSS_VALUE_LIGHTER: C2RustUnnamed_8 = 311;
pub const LXB_CSS_VALUE_BOLDER: C2RustUnnamed_8 = 310;
pub const LXB_CSS_VALUE_BOLD: C2RustUnnamed_8 = 309;
pub const LXB_CSS_VALUE_OBLIQUE: C2RustUnnamed_8 = 308;
pub const LXB_CSS_VALUE_ITALIC: C2RustUnnamed_8 = 307;
pub const LXB_CSS_VALUE_ULTRA_EXPANDED: C2RustUnnamed_8 = 306;
pub const LXB_CSS_VALUE_EXTRA_EXPANDED: C2RustUnnamed_8 = 305;
pub const LXB_CSS_VALUE_EXPANDED: C2RustUnnamed_8 = 304;
pub const LXB_CSS_VALUE_SEMI_EXPANDED: C2RustUnnamed_8 = 303;
pub const LXB_CSS_VALUE_SEMI_CONDENSED: C2RustUnnamed_8 = 302;
pub const LXB_CSS_VALUE_CONDENSED: C2RustUnnamed_8 = 301;
pub const LXB_CSS_VALUE_EXTRA_CONDENSED: C2RustUnnamed_8 = 300;
pub const LXB_CSS_VALUE_ULTRA_CONDENSED: C2RustUnnamed_8 = 299;
pub const LXB_CSS_VALUE_NORMAL: C2RustUnnamed_8 = 298;
pub const LXB_CSS_VALUE_SMALLER: C2RustUnnamed_8 = 297;
pub const LXB_CSS_VALUE_LARGER: C2RustUnnamed_8 = 296;
pub const LXB_CSS_VALUE_XXX_LARGE: C2RustUnnamed_8 = 295;
pub const LXB_CSS_VALUE_XX_LARGE: C2RustUnnamed_8 = 294;
pub const LXB_CSS_VALUE_X_LARGE: C2RustUnnamed_8 = 293;
pub const LXB_CSS_VALUE_LARGE: C2RustUnnamed_8 = 292;
pub const LXB_CSS_VALUE_SMALL: C2RustUnnamed_8 = 291;
pub const LXB_CSS_VALUE_X_SMALL: C2RustUnnamed_8 = 290;
pub const LXB_CSS_VALUE_XX_SMALL: C2RustUnnamed_8 = 289;
pub const LXB_CSS_VALUE_UI_ROUNDED: C2RustUnnamed_8 = 288;
pub const LXB_CSS_VALUE_UI_MONOSPACE: C2RustUnnamed_8 = 287;
pub const LXB_CSS_VALUE_UI_SANS_SERIF: C2RustUnnamed_8 = 286;
pub const LXB_CSS_VALUE_UI_SERIF: C2RustUnnamed_8 = 285;
pub const LXB_CSS_VALUE_FANGSONG: C2RustUnnamed_8 = 284;
pub const LXB_CSS_VALUE_MATH: C2RustUnnamed_8 = 283;
pub const LXB_CSS_VALUE_EMOJI: C2RustUnnamed_8 = 282;
pub const LXB_CSS_VALUE_SYSTEM_UI: C2RustUnnamed_8 = 281;
pub const LXB_CSS_VALUE_MONOSPACE: C2RustUnnamed_8 = 280;
pub const LXB_CSS_VALUE_FANTASY: C2RustUnnamed_8 = 279;
pub const LXB_CSS_VALUE_CURSIVE: C2RustUnnamed_8 = 278;
pub const LXB_CSS_VALUE_SANS_SERIF: C2RustUnnamed_8 = 277;
pub const LXB_CSS_VALUE_SERIF: C2RustUnnamed_8 = 276;
pub const LXB_CSS_VALUE_PAGE: C2RustUnnamed_8 = 275;
pub const LXB_CSS_VALUE_REGION: C2RustUnnamed_8 = 274;
pub const LXB_CSS_VALUE__INTEGER: C2RustUnnamed_8 = 273;
pub const LXB_CSS_VALUE_SNAP_INLINE: C2RustUnnamed_8 = 272;
pub const LXB_CSS_VALUE_NEAR: C2RustUnnamed_8 = 271;
pub const LXB_CSS_VALUE_END: C2RustUnnamed_8 = 270;
pub const LXB_CSS_VALUE_START: C2RustUnnamed_8 = 269;
pub const LXB_CSS_VALUE_SNAP_BLOCK: C2RustUnnamed_8 = 268;
pub const LXB_CSS_VALUE_WRAP_REVERSE: C2RustUnnamed_8 = 267;
pub const LXB_CSS_VALUE_WRAP: C2RustUnnamed_8 = 266;
pub const LXB_CSS_VALUE_NOWRAP: C2RustUnnamed_8 = 265;
pub const LXB_CSS_VALUE__NUMBER: C2RustUnnamed_8 = 264;
pub const LXB_CSS_VALUE_COLUMN_REVERSE: C2RustUnnamed_8 = 263;
pub const LXB_CSS_VALUE_COLUMN: C2RustUnnamed_8 = 262;
pub const LXB_CSS_VALUE_ROW_REVERSE: C2RustUnnamed_8 = 261;
pub const LXB_CSS_VALUE_ROW: C2RustUnnamed_8 = 260;
pub const LXB_CSS_VALUE_CONTENT: C2RustUnnamed_8 = 259;
pub const LXB_CSS_VALUE_HANGING: C2RustUnnamed_8 = 258;
pub const LXB_CSS_VALUE_INLINE_GRID: C2RustUnnamed_8 = 257;
pub const LXB_CSS_VALUE_INLINE_FLEX: C2RustUnnamed_8 = 256;
pub const LXB_CSS_VALUE_INLINE_TABLE: C2RustUnnamed_8 = 255;
pub const LXB_CSS_VALUE_INLINE_BLOCK: C2RustUnnamed_8 = 254;
pub const LXB_CSS_VALUE_CONTENTS: C2RustUnnamed_8 = 253;
pub const LXB_CSS_VALUE_RUBY_TEXT_CONTAINER: C2RustUnnamed_8 = 252;
pub const LXB_CSS_VALUE_RUBY_BASE_CONTAINER: C2RustUnnamed_8 = 251;
pub const LXB_CSS_VALUE_RUBY_TEXT: C2RustUnnamed_8 = 250;
pub const LXB_CSS_VALUE_RUBY_BASE: C2RustUnnamed_8 = 249;
pub const LXB_CSS_VALUE_TABLE_CAPTION: C2RustUnnamed_8 = 248;
pub const LXB_CSS_VALUE_TABLE_COLUMN: C2RustUnnamed_8 = 247;
pub const LXB_CSS_VALUE_TABLE_COLUMN_GROUP: C2RustUnnamed_8 = 246;
pub const LXB_CSS_VALUE_TABLE_CELL: C2RustUnnamed_8 = 245;
pub const LXB_CSS_VALUE_TABLE_ROW: C2RustUnnamed_8 = 244;
pub const LXB_CSS_VALUE_TABLE_FOOTER_GROUP: C2RustUnnamed_8 = 243;
pub const LXB_CSS_VALUE_TABLE_HEADER_GROUP: C2RustUnnamed_8 = 242;
pub const LXB_CSS_VALUE_TABLE_ROW_GROUP: C2RustUnnamed_8 = 241;
pub const LXB_CSS_VALUE_LIST_ITEM: C2RustUnnamed_8 = 240;
pub const LXB_CSS_VALUE_RUBY: C2RustUnnamed_8 = 239;
pub const LXB_CSS_VALUE_GRID: C2RustUnnamed_8 = 238;
pub const LXB_CSS_VALUE_FLEX: C2RustUnnamed_8 = 237;
pub const LXB_CSS_VALUE_TABLE: C2RustUnnamed_8 = 236;
pub const LXB_CSS_VALUE_FLOW_ROOT: C2RustUnnamed_8 = 235;
pub const LXB_CSS_VALUE_FLOW: C2RustUnnamed_8 = 234;
pub const LXB_CSS_VALUE_RUN_IN: C2RustUnnamed_8 = 233;
pub const LXB_CSS_VALUE_INLINE: C2RustUnnamed_8 = 232;
pub const LXB_CSS_VALUE_BLOCK: C2RustUnnamed_8 = 231;
pub const LXB_CSS_VALUE_RTL: C2RustUnnamed_8 = 230;
pub const LXB_CSS_VALUE_LTR: C2RustUnnamed_8 = 229;
pub const LXB_CSS_VALUE_COLOR: C2RustUnnamed_8 = 228;
pub const LXB_CSS_VALUE_OKLCH: C2RustUnnamed_8 = 227;
pub const LXB_CSS_VALUE_OKLAB: C2RustUnnamed_8 = 226;
pub const LXB_CSS_VALUE_LCH: C2RustUnnamed_8 = 225;
pub const LXB_CSS_VALUE_LAB: C2RustUnnamed_8 = 224;
pub const LXB_CSS_VALUE_HWB: C2RustUnnamed_8 = 223;
pub const LXB_CSS_VALUE_HSLA: C2RustUnnamed_8 = 222;
pub const LXB_CSS_VALUE_HSL: C2RustUnnamed_8 = 221;
pub const LXB_CSS_VALUE_RGBA: C2RustUnnamed_8 = 220;
pub const LXB_CSS_VALUE_RGB: C2RustUnnamed_8 = 219;
pub const LXB_CSS_VALUE_ACCENTCOLORTEXT: C2RustUnnamed_8 = 218;
pub const LXB_CSS_VALUE_ACCENTCOLOR: C2RustUnnamed_8 = 217;
pub const LXB_CSS_VALUE_GRAYTEXT: C2RustUnnamed_8 = 216;
pub const LXB_CSS_VALUE_MARKTEXT: C2RustUnnamed_8 = 215;
pub const LXB_CSS_VALUE_MARK: C2RustUnnamed_8 = 214;
pub const LXB_CSS_VALUE_SELECTEDITEMTEXT: C2RustUnnamed_8 = 213;
pub const LXB_CSS_VALUE_SELECTEDITEM: C2RustUnnamed_8 = 212;
pub const LXB_CSS_VALUE_HIGHLIGHTTEXT: C2RustUnnamed_8 = 211;
pub const LXB_CSS_VALUE_HIGHLIGHT: C2RustUnnamed_8 = 210;
pub const LXB_CSS_VALUE_FIELDTEXT: C2RustUnnamed_8 = 209;
pub const LXB_CSS_VALUE_FIELD: C2RustUnnamed_8 = 208;
pub const LXB_CSS_VALUE_BUTTONBORDER: C2RustUnnamed_8 = 207;
pub const LXB_CSS_VALUE_BUTTONTEXT: C2RustUnnamed_8 = 206;
pub const LXB_CSS_VALUE_BUTTONFACE: C2RustUnnamed_8 = 205;
pub const LXB_CSS_VALUE_ACTIVETEXT: C2RustUnnamed_8 = 204;
pub const LXB_CSS_VALUE_VISITEDTEXT: C2RustUnnamed_8 = 203;
pub const LXB_CSS_VALUE_LINKTEXT: C2RustUnnamed_8 = 202;
pub const LXB_CSS_VALUE_CANVASTEXT: C2RustUnnamed_8 = 201;
pub const LXB_CSS_VALUE_CANVAS: C2RustUnnamed_8 = 200;
pub const LXB_CSS_VALUE_YELLOWGREEN: C2RustUnnamed_8 = 199;
pub const LXB_CSS_VALUE_YELLOW: C2RustUnnamed_8 = 198;
pub const LXB_CSS_VALUE_WHITESMOKE: C2RustUnnamed_8 = 197;
pub const LXB_CSS_VALUE_WHITE: C2RustUnnamed_8 = 196;
pub const LXB_CSS_VALUE_WHEAT: C2RustUnnamed_8 = 195;
pub const LXB_CSS_VALUE_VIOLET: C2RustUnnamed_8 = 194;
pub const LXB_CSS_VALUE_TURQUOISE: C2RustUnnamed_8 = 193;
pub const LXB_CSS_VALUE_TOMATO: C2RustUnnamed_8 = 192;
pub const LXB_CSS_VALUE_THISTLE: C2RustUnnamed_8 = 191;
pub const LXB_CSS_VALUE_TEAL: C2RustUnnamed_8 = 190;
pub const LXB_CSS_VALUE_TAN: C2RustUnnamed_8 = 189;
pub const LXB_CSS_VALUE_STEELBLUE: C2RustUnnamed_8 = 188;
pub const LXB_CSS_VALUE_SPRINGGREEN: C2RustUnnamed_8 = 187;
pub const LXB_CSS_VALUE_SNOW: C2RustUnnamed_8 = 186;
pub const LXB_CSS_VALUE_SLATEGREY: C2RustUnnamed_8 = 185;
pub const LXB_CSS_VALUE_SLATEGRAY: C2RustUnnamed_8 = 184;
pub const LXB_CSS_VALUE_SLATEBLUE: C2RustUnnamed_8 = 183;
pub const LXB_CSS_VALUE_SKYBLUE: C2RustUnnamed_8 = 182;
pub const LXB_CSS_VALUE_SILVER: C2RustUnnamed_8 = 181;
pub const LXB_CSS_VALUE_SIENNA: C2RustUnnamed_8 = 180;
pub const LXB_CSS_VALUE_SEASHELL: C2RustUnnamed_8 = 179;
pub const LXB_CSS_VALUE_SEAGREEN: C2RustUnnamed_8 = 178;
pub const LXB_CSS_VALUE_SANDYBROWN: C2RustUnnamed_8 = 177;
pub const LXB_CSS_VALUE_SALMON: C2RustUnnamed_8 = 176;
pub const LXB_CSS_VALUE_SADDLEBROWN: C2RustUnnamed_8 = 175;
pub const LXB_CSS_VALUE_ROYALBLUE: C2RustUnnamed_8 = 174;
pub const LXB_CSS_VALUE_ROSYBROWN: C2RustUnnamed_8 = 173;
pub const LXB_CSS_VALUE_RED: C2RustUnnamed_8 = 172;
pub const LXB_CSS_VALUE_REBECCAPURPLE: C2RustUnnamed_8 = 171;
pub const LXB_CSS_VALUE_PURPLE: C2RustUnnamed_8 = 170;
pub const LXB_CSS_VALUE_POWDERBLUE: C2RustUnnamed_8 = 169;
pub const LXB_CSS_VALUE_PLUM: C2RustUnnamed_8 = 168;
pub const LXB_CSS_VALUE_PINK: C2RustUnnamed_8 = 167;
pub const LXB_CSS_VALUE_PERU: C2RustUnnamed_8 = 166;
pub const LXB_CSS_VALUE_PEACHPUFF: C2RustUnnamed_8 = 165;
pub const LXB_CSS_VALUE_PAPAYAWHIP: C2RustUnnamed_8 = 164;
pub const LXB_CSS_VALUE_PALEVIOLETRED: C2RustUnnamed_8 = 163;
pub const LXB_CSS_VALUE_PALETURQUOISE: C2RustUnnamed_8 = 162;
pub const LXB_CSS_VALUE_PALEGREEN: C2RustUnnamed_8 = 161;
pub const LXB_CSS_VALUE_PALEGOLDENROD: C2RustUnnamed_8 = 160;
pub const LXB_CSS_VALUE_ORCHID: C2RustUnnamed_8 = 159;
pub const LXB_CSS_VALUE_ORANGERED: C2RustUnnamed_8 = 158;
pub const LXB_CSS_VALUE_ORANGE: C2RustUnnamed_8 = 157;
pub const LXB_CSS_VALUE_OLIVEDRAB: C2RustUnnamed_8 = 156;
pub const LXB_CSS_VALUE_OLIVE: C2RustUnnamed_8 = 155;
pub const LXB_CSS_VALUE_OLDLACE: C2RustUnnamed_8 = 154;
pub const LXB_CSS_VALUE_NAVY: C2RustUnnamed_8 = 153;
pub const LXB_CSS_VALUE_NAVAJOWHITE: C2RustUnnamed_8 = 152;
pub const LXB_CSS_VALUE_MOCCASIN: C2RustUnnamed_8 = 151;
pub const LXB_CSS_VALUE_MISTYROSE: C2RustUnnamed_8 = 150;
pub const LXB_CSS_VALUE_MINTCREAM: C2RustUnnamed_8 = 149;
pub const LXB_CSS_VALUE_MIDNIGHTBLUE: C2RustUnnamed_8 = 148;
pub const LXB_CSS_VALUE_MEDIUMVIOLETRED: C2RustUnnamed_8 = 147;
pub const LXB_CSS_VALUE_MEDIUMTURQUOISE: C2RustUnnamed_8 = 146;
pub const LXB_CSS_VALUE_MEDIUMSPRINGGREEN: C2RustUnnamed_8 = 145;
pub const LXB_CSS_VALUE_MEDIUMSLATEBLUE: C2RustUnnamed_8 = 144;
pub const LXB_CSS_VALUE_MEDIUMSEAGREEN: C2RustUnnamed_8 = 143;
pub const LXB_CSS_VALUE_MEDIUMPURPLE: C2RustUnnamed_8 = 142;
pub const LXB_CSS_VALUE_MEDIUMORCHID: C2RustUnnamed_8 = 141;
pub const LXB_CSS_VALUE_MEDIUMBLUE: C2RustUnnamed_8 = 140;
pub const LXB_CSS_VALUE_MEDIUMAQUAMARINE: C2RustUnnamed_8 = 139;
pub const LXB_CSS_VALUE_MAROON: C2RustUnnamed_8 = 138;
pub const LXB_CSS_VALUE_MAGENTA: C2RustUnnamed_8 = 137;
pub const LXB_CSS_VALUE_LINEN: C2RustUnnamed_8 = 136;
pub const LXB_CSS_VALUE_LIMEGREEN: C2RustUnnamed_8 = 135;
pub const LXB_CSS_VALUE_LIME: C2RustUnnamed_8 = 134;
pub const LXB_CSS_VALUE_LIGHTYELLOW: C2RustUnnamed_8 = 133;
pub const LXB_CSS_VALUE_LIGHTSTEELBLUE: C2RustUnnamed_8 = 132;
pub const LXB_CSS_VALUE_LIGHTSLATEGREY: C2RustUnnamed_8 = 131;
pub const LXB_CSS_VALUE_LIGHTSLATEGRAY: C2RustUnnamed_8 = 130;
pub const LXB_CSS_VALUE_LIGHTSKYBLUE: C2RustUnnamed_8 = 129;
pub const LXB_CSS_VALUE_LIGHTSEAGREEN: C2RustUnnamed_8 = 128;
pub const LXB_CSS_VALUE_LIGHTSALMON: C2RustUnnamed_8 = 127;
pub const LXB_CSS_VALUE_LIGHTPINK: C2RustUnnamed_8 = 126;
pub const LXB_CSS_VALUE_LIGHTGREY: C2RustUnnamed_8 = 125;
pub const LXB_CSS_VALUE_LIGHTGREEN: C2RustUnnamed_8 = 124;
pub const LXB_CSS_VALUE_LIGHTGRAY: C2RustUnnamed_8 = 123;
pub const LXB_CSS_VALUE_LIGHTGOLDENRODYELLOW: C2RustUnnamed_8 = 122;
pub const LXB_CSS_VALUE_LIGHTCYAN: C2RustUnnamed_8 = 121;
pub const LXB_CSS_VALUE_LIGHTCORAL: C2RustUnnamed_8 = 120;
pub const LXB_CSS_VALUE_LIGHTBLUE: C2RustUnnamed_8 = 119;
pub const LXB_CSS_VALUE_LEMONCHIFFON: C2RustUnnamed_8 = 118;
pub const LXB_CSS_VALUE_LAWNGREEN: C2RustUnnamed_8 = 117;
pub const LXB_CSS_VALUE_LAVENDERBLUSH: C2RustUnnamed_8 = 116;
pub const LXB_CSS_VALUE_LAVENDER: C2RustUnnamed_8 = 115;
pub const LXB_CSS_VALUE_KHAKI: C2RustUnnamed_8 = 114;
pub const LXB_CSS_VALUE_IVORY: C2RustUnnamed_8 = 113;
pub const LXB_CSS_VALUE_INDIGO: C2RustUnnamed_8 = 112;
pub const LXB_CSS_VALUE_INDIANRED: C2RustUnnamed_8 = 111;
pub const LXB_CSS_VALUE_HOTPINK: C2RustUnnamed_8 = 110;
pub const LXB_CSS_VALUE_HONEYDEW: C2RustUnnamed_8 = 109;
pub const LXB_CSS_VALUE_GREY: C2RustUnnamed_8 = 108;
pub const LXB_CSS_VALUE_GREENYELLOW: C2RustUnnamed_8 = 107;
pub const LXB_CSS_VALUE_GREEN: C2RustUnnamed_8 = 106;
pub const LXB_CSS_VALUE_GRAY: C2RustUnnamed_8 = 105;
pub const LXB_CSS_VALUE_GOLDENROD: C2RustUnnamed_8 = 104;
pub const LXB_CSS_VALUE_GOLD: C2RustUnnamed_8 = 103;
pub const LXB_CSS_VALUE_GHOSTWHITE: C2RustUnnamed_8 = 102;
pub const LXB_CSS_VALUE_GAINSBORO: C2RustUnnamed_8 = 101;
pub const LXB_CSS_VALUE_FUCHSIA: C2RustUnnamed_8 = 100;
pub const LXB_CSS_VALUE_FORESTGREEN: C2RustUnnamed_8 = 99;
pub const LXB_CSS_VALUE_FLORALWHITE: C2RustUnnamed_8 = 98;
pub const LXB_CSS_VALUE_FIREBRICK: C2RustUnnamed_8 = 97;
pub const LXB_CSS_VALUE_DODGERBLUE: C2RustUnnamed_8 = 96;
pub const LXB_CSS_VALUE_DIMGREY: C2RustUnnamed_8 = 95;
pub const LXB_CSS_VALUE_DIMGRAY: C2RustUnnamed_8 = 94;
pub const LXB_CSS_VALUE_DEEPSKYBLUE: C2RustUnnamed_8 = 93;
pub const LXB_CSS_VALUE_DEEPPINK: C2RustUnnamed_8 = 92;
pub const LXB_CSS_VALUE_DARKVIOLET: C2RustUnnamed_8 = 91;
pub const LXB_CSS_VALUE_DARKTURQUOISE: C2RustUnnamed_8 = 90;
pub const LXB_CSS_VALUE_DARKSLATEGREY: C2RustUnnamed_8 = 89;
pub const LXB_CSS_VALUE_DARKSLATEGRAY: C2RustUnnamed_8 = 88;
pub const LXB_CSS_VALUE_DARKSLATEBLUE: C2RustUnnamed_8 = 87;
pub const LXB_CSS_VALUE_DARKSEAGREEN: C2RustUnnamed_8 = 86;
pub const LXB_CSS_VALUE_DARKSALMON: C2RustUnnamed_8 = 85;
pub const LXB_CSS_VALUE_DARKRED: C2RustUnnamed_8 = 84;
pub const LXB_CSS_VALUE_DARKORCHID: C2RustUnnamed_8 = 83;
pub const LXB_CSS_VALUE_DARKORANGE: C2RustUnnamed_8 = 82;
pub const LXB_CSS_VALUE_DARKOLIVEGREEN: C2RustUnnamed_8 = 81;
pub const LXB_CSS_VALUE_DARKMAGENTA: C2RustUnnamed_8 = 80;
pub const LXB_CSS_VALUE_DARKKHAKI: C2RustUnnamed_8 = 79;
pub const LXB_CSS_VALUE_DARKGREY: C2RustUnnamed_8 = 78;
pub const LXB_CSS_VALUE_DARKGREEN: C2RustUnnamed_8 = 77;
pub const LXB_CSS_VALUE_DARKGRAY: C2RustUnnamed_8 = 76;
pub const LXB_CSS_VALUE_DARKGOLDENROD: C2RustUnnamed_8 = 75;
pub const LXB_CSS_VALUE_DARKCYAN: C2RustUnnamed_8 = 74;
pub const LXB_CSS_VALUE_DARKBLUE: C2RustUnnamed_8 = 73;
pub const LXB_CSS_VALUE_CYAN: C2RustUnnamed_8 = 72;
pub const LXB_CSS_VALUE_CRIMSON: C2RustUnnamed_8 = 71;
pub const LXB_CSS_VALUE_CORNSILK: C2RustUnnamed_8 = 70;
pub const LXB_CSS_VALUE_CORNFLOWERBLUE: C2RustUnnamed_8 = 69;
pub const LXB_CSS_VALUE_CORAL: C2RustUnnamed_8 = 68;
pub const LXB_CSS_VALUE_CHOCOLATE: C2RustUnnamed_8 = 67;
pub const LXB_CSS_VALUE_CHARTREUSE: C2RustUnnamed_8 = 66;
pub const LXB_CSS_VALUE_CADETBLUE: C2RustUnnamed_8 = 65;
pub const LXB_CSS_VALUE_BURLYWOOD: C2RustUnnamed_8 = 64;
pub const LXB_CSS_VALUE_BROWN: C2RustUnnamed_8 = 63;
pub const LXB_CSS_VALUE_BLUEVIOLET: C2RustUnnamed_8 = 62;
pub const LXB_CSS_VALUE_BLUE: C2RustUnnamed_8 = 61;
pub const LXB_CSS_VALUE_BLANCHEDALMOND: C2RustUnnamed_8 = 60;
pub const LXB_CSS_VALUE_BLACK: C2RustUnnamed_8 = 59;
pub const LXB_CSS_VALUE_BISQUE: C2RustUnnamed_8 = 58;
pub const LXB_CSS_VALUE_BEIGE: C2RustUnnamed_8 = 57;
pub const LXB_CSS_VALUE_AZURE: C2RustUnnamed_8 = 56;
pub const LXB_CSS_VALUE_AQUAMARINE: C2RustUnnamed_8 = 55;
pub const LXB_CSS_VALUE_AQUA: C2RustUnnamed_8 = 54;
pub const LXB_CSS_VALUE_ANTIQUEWHITE: C2RustUnnamed_8 = 53;
pub const LXB_CSS_VALUE_ALICEBLUE: C2RustUnnamed_8 = 52;
pub const LXB_CSS_VALUE_HEX: C2RustUnnamed_8 = 51;
pub const LXB_CSS_VALUE_TRANSPARENT: C2RustUnnamed_8 = 50;
pub const LXB_CSS_VALUE_CURRENTCOLOR: C2RustUnnamed_8 = 49;
pub const LXB_CSS_VALUE_RIGHT: C2RustUnnamed_8 = 48;
pub const LXB_CSS_VALUE_LEFT: C2RustUnnamed_8 = 47;
pub const LXB_CSS_VALUE_BLOCK_END: C2RustUnnamed_8 = 46;
pub const LXB_CSS_VALUE_BLOCK_START: C2RustUnnamed_8 = 45;
pub const LXB_CSS_VALUE_INLINE_END: C2RustUnnamed_8 = 44;
pub const LXB_CSS_VALUE_INLINE_START: C2RustUnnamed_8 = 43;
pub const LXB_CSS_VALUE_BORDER_BOX: C2RustUnnamed_8 = 42;
pub const LXB_CSS_VALUE_CONTENT_BOX: C2RustUnnamed_8 = 41;
pub const LXB_CSS_VALUE_OUTSET: C2RustUnnamed_8 = 40;
pub const LXB_CSS_VALUE_INSET: C2RustUnnamed_8 = 39;
pub const LXB_CSS_VALUE_RIDGE: C2RustUnnamed_8 = 38;
pub const LXB_CSS_VALUE_GROOVE: C2RustUnnamed_8 = 37;
pub const LXB_CSS_VALUE_DOUBLE: C2RustUnnamed_8 = 36;
pub const LXB_CSS_VALUE_SOLID: C2RustUnnamed_8 = 35;
pub const LXB_CSS_VALUE_DASHED: C2RustUnnamed_8 = 34;
pub const LXB_CSS_VALUE_DOTTED: C2RustUnnamed_8 = 33;
pub const LXB_CSS_VALUE_HIDDEN: C2RustUnnamed_8 = 32;
pub const LXB_CSS_VALUE_NONE: C2RustUnnamed_8 = 31;
pub const LXB_CSS_VALUE_THICK: C2RustUnnamed_8 = 30;
pub const LXB_CSS_VALUE_MEDIUM: C2RustUnnamed_8 = 29;
pub const LXB_CSS_VALUE_THIN: C2RustUnnamed_8 = 28;
pub const LXB_CSS_VALUE_LAST: C2RustUnnamed_8 = 27;
pub const LXB_CSS_VALUE_FIRST: C2RustUnnamed_8 = 26;
pub const LXB_CSS_VALUE_BOTTOM: C2RustUnnamed_8 = 25;
pub const LXB_CSS_VALUE_TOP: C2RustUnnamed_8 = 24;
pub const LXB_CSS_VALUE_SUPER: C2RustUnnamed_8 = 23;
pub const LXB_CSS_VALUE_SUB: C2RustUnnamed_8 = 22;
pub const LXB_CSS_VALUE__PERCENTAGE: C2RustUnnamed_8 = 21;
pub const LXB_CSS_VALUE__LENGTH: C2RustUnnamed_8 = 20;
pub const LXB_CSS_VALUE_TEXT_TOP: C2RustUnnamed_8 = 19;
pub const LXB_CSS_VALUE_MATHEMATICAL: C2RustUnnamed_8 = 18;
pub const LXB_CSS_VALUE_CENTRAL: C2RustUnnamed_8 = 17;
pub const LXB_CSS_VALUE_MIDDLE: C2RustUnnamed_8 = 16;
pub const LXB_CSS_VALUE_IDEOGRAPHIC: C2RustUnnamed_8 = 15;
pub const LXB_CSS_VALUE_ALPHABETIC: C2RustUnnamed_8 = 14;
pub const LXB_CSS_VALUE_TEXT_BOTTOM: C2RustUnnamed_8 = 13;
pub const LXB_CSS_VALUE_AUTO: C2RustUnnamed_8 = 12;
pub const LXB_CSS_VALUE_BASELINE: C2RustUnnamed_8 = 11;
pub const LXB_CSS_VALUE_STRETCH: C2RustUnnamed_8 = 10;
pub const LXB_CSS_VALUE_SPACE_AROUND: C2RustUnnamed_8 = 9;
pub const LXB_CSS_VALUE_SPACE_BETWEEN: C2RustUnnamed_8 = 8;
pub const LXB_CSS_VALUE_CENTER: C2RustUnnamed_8 = 7;
pub const LXB_CSS_VALUE_FLEX_END: C2RustUnnamed_8 = 6;
pub const LXB_CSS_VALUE_FLEX_START: C2RustUnnamed_8 = 5;
pub const LXB_CSS_VALUE_REVERT: C2RustUnnamed_8 = 4;
pub const LXB_CSS_VALUE_UNSET: C2RustUnnamed_8 = 3;
pub const LXB_CSS_VALUE_INHERIT: C2RustUnnamed_8 = 2;
pub const LXB_CSS_VALUE_INITIAL: C2RustUnnamed_8 = 1;
pub const LXB_CSS_VALUE__UNDEF: C2RustUnnamed_8 = 0;
pub type C2RustUnnamed_9 = ::core::ffi::c_uint;
pub const LXB_CSS_PROPERTY__LAST_ENTRY: C2RustUnnamed_9 = 103;
pub const LXB_CSS_PROPERTY_Z_INDEX: C2RustUnnamed_9 = 102;
pub const LXB_CSS_PROPERTY_WRITING_MODE: C2RustUnnamed_9 = 101;
pub const LXB_CSS_PROPERTY_WRAP_THROUGH: C2RustUnnamed_9 = 100;
pub const LXB_CSS_PROPERTY_WRAP_FLOW: C2RustUnnamed_9 = 99;
pub const LXB_CSS_PROPERTY_WORD_WRAP: C2RustUnnamed_9 = 98;
pub const LXB_CSS_PROPERTY_WORD_SPACING: C2RustUnnamed_9 = 97;
pub const LXB_CSS_PROPERTY_WORD_BREAK: C2RustUnnamed_9 = 96;
pub const LXB_CSS_PROPERTY_WIDTH: C2RustUnnamed_9 = 95;
pub const LXB_CSS_PROPERTY_WHITE_SPACE: C2RustUnnamed_9 = 94;
pub const LXB_CSS_PROPERTY_VISIBILITY: C2RustUnnamed_9 = 93;
pub const LXB_CSS_PROPERTY_VERTICAL_ALIGN: C2RustUnnamed_9 = 92;
pub const LXB_CSS_PROPERTY_UNICODE_BIDI: C2RustUnnamed_9 = 91;
pub const LXB_CSS_PROPERTY_TOP: C2RustUnnamed_9 = 90;
pub const LXB_CSS_PROPERTY_TEXT_TRANSFORM: C2RustUnnamed_9 = 89;
pub const LXB_CSS_PROPERTY_TEXT_OVERFLOW: C2RustUnnamed_9 = 88;
pub const LXB_CSS_PROPERTY_TEXT_ORIENTATION: C2RustUnnamed_9 = 87;
pub const LXB_CSS_PROPERTY_TEXT_JUSTIFY: C2RustUnnamed_9 = 86;
pub const LXB_CSS_PROPERTY_TEXT_INDENT: C2RustUnnamed_9 = 85;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_STYLE: C2RustUnnamed_9 = 84;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_LINE: C2RustUnnamed_9 = 83;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION_COLOR: C2RustUnnamed_9 = 82;
pub const LXB_CSS_PROPERTY_TEXT_DECORATION: C2RustUnnamed_9 = 81;
pub const LXB_CSS_PROPERTY_TEXT_COMBINE_UPRIGHT: C2RustUnnamed_9 = 80;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_LAST: C2RustUnnamed_9 = 79;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN_ALL: C2RustUnnamed_9 = 78;
pub const LXB_CSS_PROPERTY_TEXT_ALIGN: C2RustUnnamed_9 = 77;
pub const LXB_CSS_PROPERTY_TAB_SIZE: C2RustUnnamed_9 = 76;
pub const LXB_CSS_PROPERTY_RIGHT: C2RustUnnamed_9 = 75;
pub const LXB_CSS_PROPERTY_POSITION: C2RustUnnamed_9 = 74;
pub const LXB_CSS_PROPERTY_PADDING_TOP: C2RustUnnamed_9 = 73;
pub const LXB_CSS_PROPERTY_PADDING_RIGHT: C2RustUnnamed_9 = 72;
pub const LXB_CSS_PROPERTY_PADDING_LEFT: C2RustUnnamed_9 = 71;
pub const LXB_CSS_PROPERTY_PADDING_BOTTOM: C2RustUnnamed_9 = 70;
pub const LXB_CSS_PROPERTY_PADDING: C2RustUnnamed_9 = 69;
pub const LXB_CSS_PROPERTY_OVERFLOW_Y: C2RustUnnamed_9 = 68;
pub const LXB_CSS_PROPERTY_OVERFLOW_X: C2RustUnnamed_9 = 67;
pub const LXB_CSS_PROPERTY_OVERFLOW_WRAP: C2RustUnnamed_9 = 66;
pub const LXB_CSS_PROPERTY_OVERFLOW_INLINE: C2RustUnnamed_9 = 65;
pub const LXB_CSS_PROPERTY_OVERFLOW_BLOCK: C2RustUnnamed_9 = 64;
pub const LXB_CSS_PROPERTY_ORDER: C2RustUnnamed_9 = 63;
pub const LXB_CSS_PROPERTY_OPACITY: C2RustUnnamed_9 = 62;
pub const LXB_CSS_PROPERTY_MIN_WIDTH: C2RustUnnamed_9 = 61;
pub const LXB_CSS_PROPERTY_MIN_HEIGHT: C2RustUnnamed_9 = 60;
pub const LXB_CSS_PROPERTY_MAX_WIDTH: C2RustUnnamed_9 = 59;
pub const LXB_CSS_PROPERTY_MAX_HEIGHT: C2RustUnnamed_9 = 58;
pub const LXB_CSS_PROPERTY_MARGIN_TOP: C2RustUnnamed_9 = 57;
pub const LXB_CSS_PROPERTY_MARGIN_RIGHT: C2RustUnnamed_9 = 56;
pub const LXB_CSS_PROPERTY_MARGIN_LEFT: C2RustUnnamed_9 = 55;
pub const LXB_CSS_PROPERTY_MARGIN_BOTTOM: C2RustUnnamed_9 = 54;
pub const LXB_CSS_PROPERTY_MARGIN: C2RustUnnamed_9 = 53;
pub const LXB_CSS_PROPERTY_LINE_HEIGHT: C2RustUnnamed_9 = 52;
pub const LXB_CSS_PROPERTY_LINE_BREAK: C2RustUnnamed_9 = 51;
pub const LXB_CSS_PROPERTY_LETTER_SPACING: C2RustUnnamed_9 = 50;
pub const LXB_CSS_PROPERTY_LEFT: C2RustUnnamed_9 = 49;
pub const LXB_CSS_PROPERTY_JUSTIFY_CONTENT: C2RustUnnamed_9 = 48;
pub const LXB_CSS_PROPERTY_INSET_INLINE_START: C2RustUnnamed_9 = 47;
pub const LXB_CSS_PROPERTY_INSET_INLINE_END: C2RustUnnamed_9 = 46;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_START: C2RustUnnamed_9 = 45;
pub const LXB_CSS_PROPERTY_INSET_BLOCK_END: C2RustUnnamed_9 = 44;
pub const LXB_CSS_PROPERTY_HYPHENS: C2RustUnnamed_9 = 43;
pub const LXB_CSS_PROPERTY_HEIGHT: C2RustUnnamed_9 = 42;
pub const LXB_CSS_PROPERTY_HANGING_PUNCTUATION: C2RustUnnamed_9 = 41;
pub const LXB_CSS_PROPERTY_FONT_WEIGHT: C2RustUnnamed_9 = 40;
pub const LXB_CSS_PROPERTY_FONT_STYLE: C2RustUnnamed_9 = 39;
pub const LXB_CSS_PROPERTY_FONT_STRETCH: C2RustUnnamed_9 = 38;
pub const LXB_CSS_PROPERTY_FONT_SIZE: C2RustUnnamed_9 = 37;
pub const LXB_CSS_PROPERTY_FONT_FAMILY: C2RustUnnamed_9 = 36;
pub const LXB_CSS_PROPERTY_FLOAT_REFERENCE: C2RustUnnamed_9 = 35;
pub const LXB_CSS_PROPERTY_FLOAT_OFFSET: C2RustUnnamed_9 = 34;
pub const LXB_CSS_PROPERTY_FLOAT_DEFER: C2RustUnnamed_9 = 33;
pub const LXB_CSS_PROPERTY_FLOAT: C2RustUnnamed_9 = 32;
pub const LXB_CSS_PROPERTY_FLEX_WRAP: C2RustUnnamed_9 = 31;
pub const LXB_CSS_PROPERTY_FLEX_SHRINK: C2RustUnnamed_9 = 30;
pub const LXB_CSS_PROPERTY_FLEX_GROW: C2RustUnnamed_9 = 29;
pub const LXB_CSS_PROPERTY_FLEX_FLOW: C2RustUnnamed_9 = 28;
pub const LXB_CSS_PROPERTY_FLEX_DIRECTION: C2RustUnnamed_9 = 27;
pub const LXB_CSS_PROPERTY_FLEX_BASIS: C2RustUnnamed_9 = 26;
pub const LXB_CSS_PROPERTY_FLEX: C2RustUnnamed_9 = 25;
pub const LXB_CSS_PROPERTY_DOMINANT_BASELINE: C2RustUnnamed_9 = 24;
pub const LXB_CSS_PROPERTY_DISPLAY: C2RustUnnamed_9 = 23;
pub const LXB_CSS_PROPERTY_DIRECTION: C2RustUnnamed_9 = 22;
pub const LXB_CSS_PROPERTY_COLOR: C2RustUnnamed_9 = 21;
pub const LXB_CSS_PROPERTY_CLEAR: C2RustUnnamed_9 = 20;
pub const LXB_CSS_PROPERTY_BOX_SIZING: C2RustUnnamed_9 = 19;
pub const LXB_CSS_PROPERTY_BOTTOM: C2RustUnnamed_9 = 18;
pub const LXB_CSS_PROPERTY_BORDER_TOP_COLOR: C2RustUnnamed_9 = 17;
pub const LXB_CSS_PROPERTY_BORDER_TOP: C2RustUnnamed_9 = 16;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT_COLOR: C2RustUnnamed_9 = 15;
pub const LXB_CSS_PROPERTY_BORDER_RIGHT: C2RustUnnamed_9 = 14;
pub const LXB_CSS_PROPERTY_BORDER_LEFT_COLOR: C2RustUnnamed_9 = 13;
pub const LXB_CSS_PROPERTY_BORDER_LEFT: C2RustUnnamed_9 = 12;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM_COLOR: C2RustUnnamed_9 = 11;
pub const LXB_CSS_PROPERTY_BORDER_BOTTOM: C2RustUnnamed_9 = 10;
pub const LXB_CSS_PROPERTY_BORDER: C2RustUnnamed_9 = 9;
pub const LXB_CSS_PROPERTY_BASELINE_SOURCE: C2RustUnnamed_9 = 8;
pub const LXB_CSS_PROPERTY_BASELINE_SHIFT: C2RustUnnamed_9 = 7;
pub const LXB_CSS_PROPERTY_BACKGROUND_COLOR: C2RustUnnamed_9 = 6;
pub const LXB_CSS_PROPERTY_ALIGNMENT_BASELINE: C2RustUnnamed_9 = 5;
pub const LXB_CSS_PROPERTY_ALIGN_SELF: C2RustUnnamed_9 = 4;
pub const LXB_CSS_PROPERTY_ALIGN_ITEMS: C2RustUnnamed_9 = 3;
pub const LXB_CSS_PROPERTY_ALIGN_CONTENT: C2RustUnnamed_9 = 2;
pub const LXB_CSS_PROPERTY__CUSTOM: C2RustUnnamed_9 = 1;
pub const LXB_CSS_PROPERTY__UNDEF: C2RustUnnamed_9 = 0;
pub type C2RustUnnamed_10 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_CONTENT_STRETCH: C2RustUnnamed_10 = 10;
pub const LXB_CSS_ALIGN_CONTENT_SPACE_AROUND: C2RustUnnamed_10 = 9;
pub const LXB_CSS_ALIGN_CONTENT_SPACE_BETWEEN: C2RustUnnamed_10 = 8;
pub const LXB_CSS_ALIGN_CONTENT_CENTER: C2RustUnnamed_10 = 7;
pub const LXB_CSS_ALIGN_CONTENT_FLEX_END: C2RustUnnamed_10 = 6;
pub const LXB_CSS_ALIGN_CONTENT_FLEX_START: C2RustUnnamed_10 = 5;
pub type C2RustUnnamed_11 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_ITEMS_STRETCH: C2RustUnnamed_11 = 10;
pub const LXB_CSS_ALIGN_ITEMS_BASELINE: C2RustUnnamed_11 = 11;
pub const LXB_CSS_ALIGN_ITEMS_CENTER: C2RustUnnamed_11 = 7;
pub const LXB_CSS_ALIGN_ITEMS_FLEX_END: C2RustUnnamed_11 = 6;
pub const LXB_CSS_ALIGN_ITEMS_FLEX_START: C2RustUnnamed_11 = 5;
pub type C2RustUnnamed_12 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGN_SELF_STRETCH: C2RustUnnamed_12 = 10;
pub const LXB_CSS_ALIGN_SELF_BASELINE: C2RustUnnamed_12 = 11;
pub const LXB_CSS_ALIGN_SELF_CENTER: C2RustUnnamed_12 = 7;
pub const LXB_CSS_ALIGN_SELF_FLEX_END: C2RustUnnamed_12 = 6;
pub const LXB_CSS_ALIGN_SELF_FLEX_START: C2RustUnnamed_12 = 5;
pub const LXB_CSS_ALIGN_SELF_AUTO: C2RustUnnamed_12 = 12;
pub type C2RustUnnamed_13 = ::core::ffi::c_uint;
pub const LXB_CSS_ALIGNMENT_BASELINE_TEXT_TOP: C2RustUnnamed_13 = 19;
pub const LXB_CSS_ALIGNMENT_BASELINE_MATHEMATICAL: C2RustUnnamed_13 = 18;
pub const LXB_CSS_ALIGNMENT_BASELINE_CENTRAL: C2RustUnnamed_13 = 17;
pub const LXB_CSS_ALIGNMENT_BASELINE_MIDDLE: C2RustUnnamed_13 = 16;
pub const LXB_CSS_ALIGNMENT_BASELINE_IDEOGRAPHIC: C2RustUnnamed_13 = 15;
pub const LXB_CSS_ALIGNMENT_BASELINE_ALPHABETIC: C2RustUnnamed_13 = 14;
pub const LXB_CSS_ALIGNMENT_BASELINE_TEXT_BOTTOM: C2RustUnnamed_13 = 13;
pub const LXB_CSS_ALIGNMENT_BASELINE_BASELINE: C2RustUnnamed_13 = 11;
pub type C2RustUnnamed_14 = ::core::ffi::c_uint;
pub const LXB_CSS_BASELINE_SOURCE_LAST: C2RustUnnamed_14 = 27;
pub const LXB_CSS_BASELINE_SOURCE_FIRST: C2RustUnnamed_14 = 26;
pub const LXB_CSS_BASELINE_SOURCE_AUTO: C2RustUnnamed_14 = 12;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const LXB_CSS_BORDER__LENGTH: C2RustUnnamed_15 = 20;
pub const LXB_CSS_BORDER_OUTSET: C2RustUnnamed_15 = 40;
pub const LXB_CSS_BORDER_INSET: C2RustUnnamed_15 = 39;
pub const LXB_CSS_BORDER_RIDGE: C2RustUnnamed_15 = 38;
pub const LXB_CSS_BORDER_GROOVE: C2RustUnnamed_15 = 37;
pub const LXB_CSS_BORDER_DOUBLE: C2RustUnnamed_15 = 36;
pub const LXB_CSS_BORDER_SOLID: C2RustUnnamed_15 = 35;
pub const LXB_CSS_BORDER_DASHED: C2RustUnnamed_15 = 34;
pub const LXB_CSS_BORDER_DOTTED: C2RustUnnamed_15 = 33;
pub const LXB_CSS_BORDER_HIDDEN: C2RustUnnamed_15 = 32;
pub const LXB_CSS_BORDER_NONE: C2RustUnnamed_15 = 31;
pub const LXB_CSS_BORDER_THICK: C2RustUnnamed_15 = 30;
pub const LXB_CSS_BORDER_MEDIUM: C2RustUnnamed_15 = 29;
pub const LXB_CSS_BORDER_THIN: C2RustUnnamed_15 = 28;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const LXB_CSS_BOX_SIZING_BORDER_BOX: C2RustUnnamed_16 = 42;
pub const LXB_CSS_BOX_SIZING_CONTENT_BOX: C2RustUnnamed_16 = 41;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const LXB_CSS_CLEAR_NONE: C2RustUnnamed_17 = 31;
pub const LXB_CSS_CLEAR_BOTTOM: C2RustUnnamed_17 = 25;
pub const LXB_CSS_CLEAR_TOP: C2RustUnnamed_17 = 24;
pub const LXB_CSS_CLEAR_RIGHT: C2RustUnnamed_17 = 48;
pub const LXB_CSS_CLEAR_LEFT: C2RustUnnamed_17 = 47;
pub const LXB_CSS_CLEAR_BLOCK_END: C2RustUnnamed_17 = 46;
pub const LXB_CSS_CLEAR_BLOCK_START: C2RustUnnamed_17 = 45;
pub const LXB_CSS_CLEAR_INLINE_END: C2RustUnnamed_17 = 44;
pub const LXB_CSS_CLEAR_INLINE_START: C2RustUnnamed_17 = 43;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const LXB_CSS_COLOR_COLOR: C2RustUnnamed_18 = 228;
pub const LXB_CSS_COLOR_OKLCH: C2RustUnnamed_18 = 227;
pub const LXB_CSS_COLOR_OKLAB: C2RustUnnamed_18 = 226;
pub const LXB_CSS_COLOR_LCH: C2RustUnnamed_18 = 225;
pub const LXB_CSS_COLOR_LAB: C2RustUnnamed_18 = 224;
pub const LXB_CSS_COLOR_HWB: C2RustUnnamed_18 = 223;
pub const LXB_CSS_COLOR_HSLA: C2RustUnnamed_18 = 222;
pub const LXB_CSS_COLOR_HSL: C2RustUnnamed_18 = 221;
pub const LXB_CSS_COLOR_RGBA: C2RustUnnamed_18 = 220;
pub const LXB_CSS_COLOR_RGB: C2RustUnnamed_18 = 219;
pub const LXB_CSS_COLOR_ACCENTCOLORTEXT: C2RustUnnamed_18 = 218;
pub const LXB_CSS_COLOR_ACCENTCOLOR: C2RustUnnamed_18 = 217;
pub const LXB_CSS_COLOR_GRAYTEXT: C2RustUnnamed_18 = 216;
pub const LXB_CSS_COLOR_MARKTEXT: C2RustUnnamed_18 = 215;
pub const LXB_CSS_COLOR_MARK: C2RustUnnamed_18 = 214;
pub const LXB_CSS_COLOR_SELECTEDITEMTEXT: C2RustUnnamed_18 = 213;
pub const LXB_CSS_COLOR_SELECTEDITEM: C2RustUnnamed_18 = 212;
pub const LXB_CSS_COLOR_HIGHLIGHTTEXT: C2RustUnnamed_18 = 211;
pub const LXB_CSS_COLOR_HIGHLIGHT: C2RustUnnamed_18 = 210;
pub const LXB_CSS_COLOR_FIELDTEXT: C2RustUnnamed_18 = 209;
pub const LXB_CSS_COLOR_FIELD: C2RustUnnamed_18 = 208;
pub const LXB_CSS_COLOR_BUTTONBORDER: C2RustUnnamed_18 = 207;
pub const LXB_CSS_COLOR_BUTTONTEXT: C2RustUnnamed_18 = 206;
pub const LXB_CSS_COLOR_BUTTONFACE: C2RustUnnamed_18 = 205;
pub const LXB_CSS_COLOR_ACTIVETEXT: C2RustUnnamed_18 = 204;
pub const LXB_CSS_COLOR_VISITEDTEXT: C2RustUnnamed_18 = 203;
pub const LXB_CSS_COLOR_LINKTEXT: C2RustUnnamed_18 = 202;
pub const LXB_CSS_COLOR_CANVASTEXT: C2RustUnnamed_18 = 201;
pub const LXB_CSS_COLOR_CANVAS: C2RustUnnamed_18 = 200;
pub const LXB_CSS_COLOR_YELLOWGREEN: C2RustUnnamed_18 = 199;
pub const LXB_CSS_COLOR_YELLOW: C2RustUnnamed_18 = 198;
pub const LXB_CSS_COLOR_WHITESMOKE: C2RustUnnamed_18 = 197;
pub const LXB_CSS_COLOR_WHITE: C2RustUnnamed_18 = 196;
pub const LXB_CSS_COLOR_WHEAT: C2RustUnnamed_18 = 195;
pub const LXB_CSS_COLOR_VIOLET: C2RustUnnamed_18 = 194;
pub const LXB_CSS_COLOR_TURQUOISE: C2RustUnnamed_18 = 193;
pub const LXB_CSS_COLOR_TOMATO: C2RustUnnamed_18 = 192;
pub const LXB_CSS_COLOR_THISTLE: C2RustUnnamed_18 = 191;
pub const LXB_CSS_COLOR_TEAL: C2RustUnnamed_18 = 190;
pub const LXB_CSS_COLOR_TAN: C2RustUnnamed_18 = 189;
pub const LXB_CSS_COLOR_STEELBLUE: C2RustUnnamed_18 = 188;
pub const LXB_CSS_COLOR_SPRINGGREEN: C2RustUnnamed_18 = 187;
pub const LXB_CSS_COLOR_SNOW: C2RustUnnamed_18 = 186;
pub const LXB_CSS_COLOR_SLATEGREY: C2RustUnnamed_18 = 185;
pub const LXB_CSS_COLOR_SLATEGRAY: C2RustUnnamed_18 = 184;
pub const LXB_CSS_COLOR_SLATEBLUE: C2RustUnnamed_18 = 183;
pub const LXB_CSS_COLOR_SKYBLUE: C2RustUnnamed_18 = 182;
pub const LXB_CSS_COLOR_SILVER: C2RustUnnamed_18 = 181;
pub const LXB_CSS_COLOR_SIENNA: C2RustUnnamed_18 = 180;
pub const LXB_CSS_COLOR_SEASHELL: C2RustUnnamed_18 = 179;
pub const LXB_CSS_COLOR_SEAGREEN: C2RustUnnamed_18 = 178;
pub const LXB_CSS_COLOR_SANDYBROWN: C2RustUnnamed_18 = 177;
pub const LXB_CSS_COLOR_SALMON: C2RustUnnamed_18 = 176;
pub const LXB_CSS_COLOR_SADDLEBROWN: C2RustUnnamed_18 = 175;
pub const LXB_CSS_COLOR_ROYALBLUE: C2RustUnnamed_18 = 174;
pub const LXB_CSS_COLOR_ROSYBROWN: C2RustUnnamed_18 = 173;
pub const LXB_CSS_COLOR_RED: C2RustUnnamed_18 = 172;
pub const LXB_CSS_COLOR_REBECCAPURPLE: C2RustUnnamed_18 = 171;
pub const LXB_CSS_COLOR_PURPLE: C2RustUnnamed_18 = 170;
pub const LXB_CSS_COLOR_POWDERBLUE: C2RustUnnamed_18 = 169;
pub const LXB_CSS_COLOR_PLUM: C2RustUnnamed_18 = 168;
pub const LXB_CSS_COLOR_PINK: C2RustUnnamed_18 = 167;
pub const LXB_CSS_COLOR_PERU: C2RustUnnamed_18 = 166;
pub const LXB_CSS_COLOR_PEACHPUFF: C2RustUnnamed_18 = 165;
pub const LXB_CSS_COLOR_PAPAYAWHIP: C2RustUnnamed_18 = 164;
pub const LXB_CSS_COLOR_PALEVIOLETRED: C2RustUnnamed_18 = 163;
pub const LXB_CSS_COLOR_PALETURQUOISE: C2RustUnnamed_18 = 162;
pub const LXB_CSS_COLOR_PALEGREEN: C2RustUnnamed_18 = 161;
pub const LXB_CSS_COLOR_PALEGOLDENROD: C2RustUnnamed_18 = 160;
pub const LXB_CSS_COLOR_ORCHID: C2RustUnnamed_18 = 159;
pub const LXB_CSS_COLOR_ORANGERED: C2RustUnnamed_18 = 158;
pub const LXB_CSS_COLOR_ORANGE: C2RustUnnamed_18 = 157;
pub const LXB_CSS_COLOR_OLIVEDRAB: C2RustUnnamed_18 = 156;
pub const LXB_CSS_COLOR_OLIVE: C2RustUnnamed_18 = 155;
pub const LXB_CSS_COLOR_OLDLACE: C2RustUnnamed_18 = 154;
pub const LXB_CSS_COLOR_NAVY: C2RustUnnamed_18 = 153;
pub const LXB_CSS_COLOR_NAVAJOWHITE: C2RustUnnamed_18 = 152;
pub const LXB_CSS_COLOR_MOCCASIN: C2RustUnnamed_18 = 151;
pub const LXB_CSS_COLOR_MISTYROSE: C2RustUnnamed_18 = 150;
pub const LXB_CSS_COLOR_MINTCREAM: C2RustUnnamed_18 = 149;
pub const LXB_CSS_COLOR_MIDNIGHTBLUE: C2RustUnnamed_18 = 148;
pub const LXB_CSS_COLOR_MEDIUMVIOLETRED: C2RustUnnamed_18 = 147;
pub const LXB_CSS_COLOR_MEDIUMTURQUOISE: C2RustUnnamed_18 = 146;
pub const LXB_CSS_COLOR_MEDIUMSPRINGGREEN: C2RustUnnamed_18 = 145;
pub const LXB_CSS_COLOR_MEDIUMSLATEBLUE: C2RustUnnamed_18 = 144;
pub const LXB_CSS_COLOR_MEDIUMSEAGREEN: C2RustUnnamed_18 = 143;
pub const LXB_CSS_COLOR_MEDIUMPURPLE: C2RustUnnamed_18 = 142;
pub const LXB_CSS_COLOR_MEDIUMORCHID: C2RustUnnamed_18 = 141;
pub const LXB_CSS_COLOR_MEDIUMBLUE: C2RustUnnamed_18 = 140;
pub const LXB_CSS_COLOR_MEDIUMAQUAMARINE: C2RustUnnamed_18 = 139;
pub const LXB_CSS_COLOR_MAROON: C2RustUnnamed_18 = 138;
pub const LXB_CSS_COLOR_MAGENTA: C2RustUnnamed_18 = 137;
pub const LXB_CSS_COLOR_LINEN: C2RustUnnamed_18 = 136;
pub const LXB_CSS_COLOR_LIMEGREEN: C2RustUnnamed_18 = 135;
pub const LXB_CSS_COLOR_LIME: C2RustUnnamed_18 = 134;
pub const LXB_CSS_COLOR_LIGHTYELLOW: C2RustUnnamed_18 = 133;
pub const LXB_CSS_COLOR_LIGHTSTEELBLUE: C2RustUnnamed_18 = 132;
pub const LXB_CSS_COLOR_LIGHTSLATEGREY: C2RustUnnamed_18 = 131;
pub const LXB_CSS_COLOR_LIGHTSLATEGRAY: C2RustUnnamed_18 = 130;
pub const LXB_CSS_COLOR_LIGHTSKYBLUE: C2RustUnnamed_18 = 129;
pub const LXB_CSS_COLOR_LIGHTSEAGREEN: C2RustUnnamed_18 = 128;
pub const LXB_CSS_COLOR_LIGHTSALMON: C2RustUnnamed_18 = 127;
pub const LXB_CSS_COLOR_LIGHTPINK: C2RustUnnamed_18 = 126;
pub const LXB_CSS_COLOR_LIGHTGREY: C2RustUnnamed_18 = 125;
pub const LXB_CSS_COLOR_LIGHTGREEN: C2RustUnnamed_18 = 124;
pub const LXB_CSS_COLOR_LIGHTGRAY: C2RustUnnamed_18 = 123;
pub const LXB_CSS_COLOR_LIGHTGOLDENRODYELLOW: C2RustUnnamed_18 = 122;
pub const LXB_CSS_COLOR_LIGHTCYAN: C2RustUnnamed_18 = 121;
pub const LXB_CSS_COLOR_LIGHTCORAL: C2RustUnnamed_18 = 120;
pub const LXB_CSS_COLOR_LIGHTBLUE: C2RustUnnamed_18 = 119;
pub const LXB_CSS_COLOR_LEMONCHIFFON: C2RustUnnamed_18 = 118;
pub const LXB_CSS_COLOR_LAWNGREEN: C2RustUnnamed_18 = 117;
pub const LXB_CSS_COLOR_LAVENDERBLUSH: C2RustUnnamed_18 = 116;
pub const LXB_CSS_COLOR_LAVENDER: C2RustUnnamed_18 = 115;
pub const LXB_CSS_COLOR_KHAKI: C2RustUnnamed_18 = 114;
pub const LXB_CSS_COLOR_IVORY: C2RustUnnamed_18 = 113;
pub const LXB_CSS_COLOR_INDIGO: C2RustUnnamed_18 = 112;
pub const LXB_CSS_COLOR_INDIANRED: C2RustUnnamed_18 = 111;
pub const LXB_CSS_COLOR_HOTPINK: C2RustUnnamed_18 = 110;
pub const LXB_CSS_COLOR_HONEYDEW: C2RustUnnamed_18 = 109;
pub const LXB_CSS_COLOR_GREY: C2RustUnnamed_18 = 108;
pub const LXB_CSS_COLOR_GREENYELLOW: C2RustUnnamed_18 = 107;
pub const LXB_CSS_COLOR_GREEN: C2RustUnnamed_18 = 106;
pub const LXB_CSS_COLOR_GRAY: C2RustUnnamed_18 = 105;
pub const LXB_CSS_COLOR_GOLDENROD: C2RustUnnamed_18 = 104;
pub const LXB_CSS_COLOR_GOLD: C2RustUnnamed_18 = 103;
pub const LXB_CSS_COLOR_GHOSTWHITE: C2RustUnnamed_18 = 102;
pub const LXB_CSS_COLOR_GAINSBORO: C2RustUnnamed_18 = 101;
pub const LXB_CSS_COLOR_FUCHSIA: C2RustUnnamed_18 = 100;
pub const LXB_CSS_COLOR_FORESTGREEN: C2RustUnnamed_18 = 99;
pub const LXB_CSS_COLOR_FLORALWHITE: C2RustUnnamed_18 = 98;
pub const LXB_CSS_COLOR_FIREBRICK: C2RustUnnamed_18 = 97;
pub const LXB_CSS_COLOR_DODGERBLUE: C2RustUnnamed_18 = 96;
pub const LXB_CSS_COLOR_DIMGREY: C2RustUnnamed_18 = 95;
pub const LXB_CSS_COLOR_DIMGRAY: C2RustUnnamed_18 = 94;
pub const LXB_CSS_COLOR_DEEPSKYBLUE: C2RustUnnamed_18 = 93;
pub const LXB_CSS_COLOR_DEEPPINK: C2RustUnnamed_18 = 92;
pub const LXB_CSS_COLOR_DARKVIOLET: C2RustUnnamed_18 = 91;
pub const LXB_CSS_COLOR_DARKTURQUOISE: C2RustUnnamed_18 = 90;
pub const LXB_CSS_COLOR_DARKSLATEGREY: C2RustUnnamed_18 = 89;
pub const LXB_CSS_COLOR_DARKSLATEGRAY: C2RustUnnamed_18 = 88;
pub const LXB_CSS_COLOR_DARKSLATEBLUE: C2RustUnnamed_18 = 87;
pub const LXB_CSS_COLOR_DARKSEAGREEN: C2RustUnnamed_18 = 86;
pub const LXB_CSS_COLOR_DARKSALMON: C2RustUnnamed_18 = 85;
pub const LXB_CSS_COLOR_DARKRED: C2RustUnnamed_18 = 84;
pub const LXB_CSS_COLOR_DARKORCHID: C2RustUnnamed_18 = 83;
pub const LXB_CSS_COLOR_DARKORANGE: C2RustUnnamed_18 = 82;
pub const LXB_CSS_COLOR_DARKOLIVEGREEN: C2RustUnnamed_18 = 81;
pub const LXB_CSS_COLOR_DARKMAGENTA: C2RustUnnamed_18 = 80;
pub const LXB_CSS_COLOR_DARKKHAKI: C2RustUnnamed_18 = 79;
pub const LXB_CSS_COLOR_DARKGREY: C2RustUnnamed_18 = 78;
pub const LXB_CSS_COLOR_DARKGREEN: C2RustUnnamed_18 = 77;
pub const LXB_CSS_COLOR_DARKGRAY: C2RustUnnamed_18 = 76;
pub const LXB_CSS_COLOR_DARKGOLDENROD: C2RustUnnamed_18 = 75;
pub const LXB_CSS_COLOR_DARKCYAN: C2RustUnnamed_18 = 74;
pub const LXB_CSS_COLOR_DARKBLUE: C2RustUnnamed_18 = 73;
pub const LXB_CSS_COLOR_CYAN: C2RustUnnamed_18 = 72;
pub const LXB_CSS_COLOR_CRIMSON: C2RustUnnamed_18 = 71;
pub const LXB_CSS_COLOR_CORNSILK: C2RustUnnamed_18 = 70;
pub const LXB_CSS_COLOR_CORNFLOWERBLUE: C2RustUnnamed_18 = 69;
pub const LXB_CSS_COLOR_CORAL: C2RustUnnamed_18 = 68;
pub const LXB_CSS_COLOR_CHOCOLATE: C2RustUnnamed_18 = 67;
pub const LXB_CSS_COLOR_CHARTREUSE: C2RustUnnamed_18 = 66;
pub const LXB_CSS_COLOR_CADETBLUE: C2RustUnnamed_18 = 65;
pub const LXB_CSS_COLOR_BURLYWOOD: C2RustUnnamed_18 = 64;
pub const LXB_CSS_COLOR_BROWN: C2RustUnnamed_18 = 63;
pub const LXB_CSS_COLOR_BLUEVIOLET: C2RustUnnamed_18 = 62;
pub const LXB_CSS_COLOR_BLUE: C2RustUnnamed_18 = 61;
pub const LXB_CSS_COLOR_BLANCHEDALMOND: C2RustUnnamed_18 = 60;
pub const LXB_CSS_COLOR_BLACK: C2RustUnnamed_18 = 59;
pub const LXB_CSS_COLOR_BISQUE: C2RustUnnamed_18 = 58;
pub const LXB_CSS_COLOR_BEIGE: C2RustUnnamed_18 = 57;
pub const LXB_CSS_COLOR_AZURE: C2RustUnnamed_18 = 56;
pub const LXB_CSS_COLOR_AQUAMARINE: C2RustUnnamed_18 = 55;
pub const LXB_CSS_COLOR_AQUA: C2RustUnnamed_18 = 54;
pub const LXB_CSS_COLOR_ANTIQUEWHITE: C2RustUnnamed_18 = 53;
pub const LXB_CSS_COLOR_ALICEBLUE: C2RustUnnamed_18 = 52;
pub const LXB_CSS_COLOR_HEX: C2RustUnnamed_18 = 51;
pub const LXB_CSS_COLOR_TRANSPARENT: C2RustUnnamed_18 = 50;
pub const LXB_CSS_COLOR_CURRENTCOLOR: C2RustUnnamed_18 = 49;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const LXB_CSS_DIRECTION_RTL: C2RustUnnamed_19 = 230;
pub const LXB_CSS_DIRECTION_LTR: C2RustUnnamed_19 = 229;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const LXB_CSS_DISPLAY_INLINE_GRID: C2RustUnnamed_20 = 257;
pub const LXB_CSS_DISPLAY_INLINE_FLEX: C2RustUnnamed_20 = 256;
pub const LXB_CSS_DISPLAY_INLINE_TABLE: C2RustUnnamed_20 = 255;
pub const LXB_CSS_DISPLAY_INLINE_BLOCK: C2RustUnnamed_20 = 254;
pub const LXB_CSS_DISPLAY_NONE: C2RustUnnamed_20 = 31;
pub const LXB_CSS_DISPLAY_CONTENTS: C2RustUnnamed_20 = 253;
pub const LXB_CSS_DISPLAY_RUBY_TEXT_CONTAINER: C2RustUnnamed_20 = 252;
pub const LXB_CSS_DISPLAY_RUBY_BASE_CONTAINER: C2RustUnnamed_20 = 251;
pub const LXB_CSS_DISPLAY_RUBY_TEXT: C2RustUnnamed_20 = 250;
pub const LXB_CSS_DISPLAY_RUBY_BASE: C2RustUnnamed_20 = 249;
pub const LXB_CSS_DISPLAY_TABLE_CAPTION: C2RustUnnamed_20 = 248;
pub const LXB_CSS_DISPLAY_TABLE_COLUMN: C2RustUnnamed_20 = 247;
pub const LXB_CSS_DISPLAY_TABLE_COLUMN_GROUP: C2RustUnnamed_20 = 246;
pub const LXB_CSS_DISPLAY_TABLE_CELL: C2RustUnnamed_20 = 245;
pub const LXB_CSS_DISPLAY_TABLE_ROW: C2RustUnnamed_20 = 244;
pub const LXB_CSS_DISPLAY_TABLE_FOOTER_GROUP: C2RustUnnamed_20 = 243;
pub const LXB_CSS_DISPLAY_TABLE_HEADER_GROUP: C2RustUnnamed_20 = 242;
pub const LXB_CSS_DISPLAY_TABLE_ROW_GROUP: C2RustUnnamed_20 = 241;
pub const LXB_CSS_DISPLAY_LIST_ITEM: C2RustUnnamed_20 = 240;
pub const LXB_CSS_DISPLAY_RUBY: C2RustUnnamed_20 = 239;
pub const LXB_CSS_DISPLAY_GRID: C2RustUnnamed_20 = 238;
pub const LXB_CSS_DISPLAY_FLEX: C2RustUnnamed_20 = 237;
pub const LXB_CSS_DISPLAY_TABLE: C2RustUnnamed_20 = 236;
pub const LXB_CSS_DISPLAY_FLOW_ROOT: C2RustUnnamed_20 = 235;
pub const LXB_CSS_DISPLAY_FLOW: C2RustUnnamed_20 = 234;
pub const LXB_CSS_DISPLAY_RUN_IN: C2RustUnnamed_20 = 233;
pub const LXB_CSS_DISPLAY_INLINE: C2RustUnnamed_20 = 232;
pub const LXB_CSS_DISPLAY_BLOCK: C2RustUnnamed_20 = 231;
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const LXB_CSS_DOMINANT_BASELINE_TEXT_TOP: C2RustUnnamed_21 = 19;
pub const LXB_CSS_DOMINANT_BASELINE_HANGING: C2RustUnnamed_21 = 258;
pub const LXB_CSS_DOMINANT_BASELINE_MATHEMATICAL: C2RustUnnamed_21 = 18;
pub const LXB_CSS_DOMINANT_BASELINE_CENTRAL: C2RustUnnamed_21 = 17;
pub const LXB_CSS_DOMINANT_BASELINE_MIDDLE: C2RustUnnamed_21 = 16;
pub const LXB_CSS_DOMINANT_BASELINE_IDEOGRAPHIC: C2RustUnnamed_21 = 15;
pub const LXB_CSS_DOMINANT_BASELINE_ALPHABETIC: C2RustUnnamed_21 = 14;
pub const LXB_CSS_DOMINANT_BASELINE_TEXT_BOTTOM: C2RustUnnamed_21 = 13;
pub const LXB_CSS_DOMINANT_BASELINE_AUTO: C2RustUnnamed_21 = 12;
pub type C2RustUnnamed_22 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_DIRECTION_COLUMN_REVERSE: C2RustUnnamed_22 = 263;
pub const LXB_CSS_FLEX_DIRECTION_COLUMN: C2RustUnnamed_22 = 262;
pub const LXB_CSS_FLEX_DIRECTION_ROW_REVERSE: C2RustUnnamed_22 = 261;
pub const LXB_CSS_FLEX_DIRECTION_ROW: C2RustUnnamed_22 = 260;
pub type C2RustUnnamed_23 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_GROW__NUMBER: C2RustUnnamed_23 = 264;
pub type C2RustUnnamed_24 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_SHRINK__NUMBER: C2RustUnnamed_24 = 264;
pub type C2RustUnnamed_25 = ::core::ffi::c_uint;
pub const LXB_CSS_FLEX_WRAP_WRAP_REVERSE: C2RustUnnamed_25 = 267;
pub const LXB_CSS_FLEX_WRAP_WRAP: C2RustUnnamed_25 = 266;
pub const LXB_CSS_FLEX_WRAP_NOWRAP: C2RustUnnamed_25 = 265;
pub type C2RustUnnamed_26 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_NONE: C2RustUnnamed_26 = 31;
pub const LXB_CSS_FLOAT_BOTTOM: C2RustUnnamed_26 = 25;
pub const LXB_CSS_FLOAT_TOP: C2RustUnnamed_26 = 24;
pub const LXB_CSS_FLOAT_RIGHT: C2RustUnnamed_26 = 48;
pub const LXB_CSS_FLOAT_LEFT: C2RustUnnamed_26 = 47;
pub const LXB_CSS_FLOAT_SNAP_INLINE: C2RustUnnamed_26 = 272;
pub const LXB_CSS_FLOAT_NEAR: C2RustUnnamed_26 = 271;
pub const LXB_CSS_FLOAT_END: C2RustUnnamed_26 = 270;
pub const LXB_CSS_FLOAT_START: C2RustUnnamed_26 = 269;
pub const LXB_CSS_FLOAT_SNAP_BLOCK: C2RustUnnamed_26 = 268;
pub const LXB_CSS_FLOAT_INLINE_END: C2RustUnnamed_26 = 44;
pub const LXB_CSS_FLOAT_INLINE_START: C2RustUnnamed_26 = 43;
pub const LXB_CSS_FLOAT_BLOCK_END: C2RustUnnamed_26 = 46;
pub const LXB_CSS_FLOAT_BLOCK_START: C2RustUnnamed_26 = 45;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_DEFER_NONE: C2RustUnnamed_27 = 31;
pub const LXB_CSS_FLOAT_DEFER_LAST: C2RustUnnamed_27 = 27;
pub const LXB_CSS_FLOAT_DEFER__INTEGER: C2RustUnnamed_27 = 273;
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const LXB_CSS_FLOAT_REFERENCE_PAGE: C2RustUnnamed_28 = 275;
pub const LXB_CSS_FLOAT_REFERENCE_REGION: C2RustUnnamed_28 = 274;
pub const LXB_CSS_FLOAT_REFERENCE_COLUMN: C2RustUnnamed_28 = 262;
pub const LXB_CSS_FLOAT_REFERENCE_INLINE: C2RustUnnamed_28 = 232;
pub type C2RustUnnamed_29 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_SIZE__LENGTH: C2RustUnnamed_29 = 20;
pub const LXB_CSS_FONT_SIZE_MATH: C2RustUnnamed_29 = 283;
pub const LXB_CSS_FONT_SIZE_SMALLER: C2RustUnnamed_29 = 297;
pub const LXB_CSS_FONT_SIZE_LARGER: C2RustUnnamed_29 = 296;
pub const LXB_CSS_FONT_SIZE_XXX_LARGE: C2RustUnnamed_29 = 295;
pub const LXB_CSS_FONT_SIZE_XX_LARGE: C2RustUnnamed_29 = 294;
pub const LXB_CSS_FONT_SIZE_X_LARGE: C2RustUnnamed_29 = 293;
pub const LXB_CSS_FONT_SIZE_LARGE: C2RustUnnamed_29 = 292;
pub const LXB_CSS_FONT_SIZE_MEDIUM: C2RustUnnamed_29 = 29;
pub const LXB_CSS_FONT_SIZE_SMALL: C2RustUnnamed_29 = 291;
pub const LXB_CSS_FONT_SIZE_X_SMALL: C2RustUnnamed_29 = 290;
pub const LXB_CSS_FONT_SIZE_XX_SMALL: C2RustUnnamed_29 = 289;
pub type C2RustUnnamed_30 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_STRETCH_ULTRA_EXPANDED: C2RustUnnamed_30 = 306;
pub const LXB_CSS_FONT_STRETCH_EXTRA_EXPANDED: C2RustUnnamed_30 = 305;
pub const LXB_CSS_FONT_STRETCH_EXPANDED: C2RustUnnamed_30 = 304;
pub const LXB_CSS_FONT_STRETCH_SEMI_EXPANDED: C2RustUnnamed_30 = 303;
pub const LXB_CSS_FONT_STRETCH_SEMI_CONDENSED: C2RustUnnamed_30 = 302;
pub const LXB_CSS_FONT_STRETCH_CONDENSED: C2RustUnnamed_30 = 301;
pub const LXB_CSS_FONT_STRETCH_EXTRA_CONDENSED: C2RustUnnamed_30 = 300;
pub const LXB_CSS_FONT_STRETCH_ULTRA_CONDENSED: C2RustUnnamed_30 = 299;
pub const LXB_CSS_FONT_STRETCH__PERCENTAGE: C2RustUnnamed_30 = 21;
pub const LXB_CSS_FONT_STRETCH_NORMAL: C2RustUnnamed_30 = 298;
pub type C2RustUnnamed_31 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_STYLE_OBLIQUE: C2RustUnnamed_31 = 308;
pub const LXB_CSS_FONT_STYLE_ITALIC: C2RustUnnamed_31 = 307;
pub const LXB_CSS_FONT_STYLE_NORMAL: C2RustUnnamed_31 = 298;
pub type C2RustUnnamed_32 = ::core::ffi::c_uint;
pub const LXB_CSS_FONT_WEIGHT_LIGHTER: C2RustUnnamed_32 = 311;
pub const LXB_CSS_FONT_WEIGHT_BOLDER: C2RustUnnamed_32 = 310;
pub const LXB_CSS_FONT_WEIGHT__NUMBER: C2RustUnnamed_32 = 264;
pub const LXB_CSS_FONT_WEIGHT_BOLD: C2RustUnnamed_32 = 309;
pub const LXB_CSS_FONT_WEIGHT_NORMAL: C2RustUnnamed_32 = 298;
pub type C2RustUnnamed_33 = ::core::ffi::c_uint;
pub const LXB_CSS_HANGING_PUNCTUATION_LAST: C2RustUnnamed_33 = 27;
pub const LXB_CSS_HANGING_PUNCTUATION_ALLOW_END: C2RustUnnamed_33 = 313;
pub const LXB_CSS_HANGING_PUNCTUATION_FORCE_END: C2RustUnnamed_33 = 312;
pub const LXB_CSS_HANGING_PUNCTUATION_FIRST: C2RustUnnamed_33 = 26;
pub const LXB_CSS_HANGING_PUNCTUATION_NONE: C2RustUnnamed_33 = 31;
pub type C2RustUnnamed_34 = ::core::ffi::c_uint;
pub const LXB_CSS_HEIGHT__ANGLE: C2RustUnnamed_34 = 316;
pub const LXB_CSS_HEIGHT__NUMBER: C2RustUnnamed_34 = 264;
pub const LXB_CSS_HEIGHT__PERCENTAGE: C2RustUnnamed_34 = 21;
pub const LXB_CSS_HEIGHT__LENGTH: C2RustUnnamed_34 = 20;
pub const LXB_CSS_HEIGHT_MAX_CONTENT: C2RustUnnamed_34 = 315;
pub const LXB_CSS_HEIGHT_MIN_CONTENT: C2RustUnnamed_34 = 314;
pub const LXB_CSS_HEIGHT_AUTO: C2RustUnnamed_34 = 12;
pub type C2RustUnnamed_35 = ::core::ffi::c_uint;
pub const LXB_CSS_HYPHENS_AUTO: C2RustUnnamed_35 = 12;
pub const LXB_CSS_HYPHENS_MANUAL: C2RustUnnamed_35 = 317;
pub const LXB_CSS_HYPHENS_NONE: C2RustUnnamed_35 = 31;
pub type C2RustUnnamed_36 = ::core::ffi::c_uint;
pub const LXB_CSS_JUSTIFY_CONTENT_SPACE_AROUND: C2RustUnnamed_36 = 9;
pub const LXB_CSS_JUSTIFY_CONTENT_SPACE_BETWEEN: C2RustUnnamed_36 = 8;
pub const LXB_CSS_JUSTIFY_CONTENT_CENTER: C2RustUnnamed_36 = 7;
pub const LXB_CSS_JUSTIFY_CONTENT_FLEX_END: C2RustUnnamed_36 = 6;
pub const LXB_CSS_JUSTIFY_CONTENT_FLEX_START: C2RustUnnamed_36 = 5;
pub type C2RustUnnamed_37 = ::core::ffi::c_uint;
pub const LXB_CSS_LETTER_SPACING__LENGTH: C2RustUnnamed_37 = 20;
pub const LXB_CSS_LETTER_SPACING_NORMAL: C2RustUnnamed_37 = 298;
pub type C2RustUnnamed_38 = ::core::ffi::c_uint;
pub const LXB_CSS_LINE_BREAK_ANYWHERE: C2RustUnnamed_38 = 320;
pub const LXB_CSS_LINE_BREAK_STRICT: C2RustUnnamed_38 = 319;
pub const LXB_CSS_LINE_BREAK_NORMAL: C2RustUnnamed_38 = 298;
pub const LXB_CSS_LINE_BREAK_LOOSE: C2RustUnnamed_38 = 318;
pub const LXB_CSS_LINE_BREAK_AUTO: C2RustUnnamed_38 = 12;
pub type C2RustUnnamed_39 = ::core::ffi::c_uint;
pub const LXB_CSS_LINE_HEIGHT__PERCENTAGE: C2RustUnnamed_39 = 21;
pub const LXB_CSS_LINE_HEIGHT__LENGTH: C2RustUnnamed_39 = 20;
pub const LXB_CSS_LINE_HEIGHT__NUMBER: C2RustUnnamed_39 = 264;
pub const LXB_CSS_LINE_HEIGHT_NORMAL: C2RustUnnamed_39 = 298;
pub type C2RustUnnamed_40 = ::core::ffi::c_uint;
pub const LXB_CSS_MAX_HEIGHT__ANGLE: C2RustUnnamed_40 = 316;
pub const LXB_CSS_MAX_HEIGHT__NUMBER: C2RustUnnamed_40 = 264;
pub const LXB_CSS_MAX_HEIGHT__PERCENTAGE: C2RustUnnamed_40 = 21;
pub const LXB_CSS_MAX_HEIGHT__LENGTH: C2RustUnnamed_40 = 20;
pub const LXB_CSS_MAX_HEIGHT_MAX_CONTENT: C2RustUnnamed_40 = 315;
pub const LXB_CSS_MAX_HEIGHT_MIN_CONTENT: C2RustUnnamed_40 = 314;
pub const LXB_CSS_MAX_HEIGHT_NONE: C2RustUnnamed_40 = 31;
pub type C2RustUnnamed_41 = ::core::ffi::c_uint;
pub const LXB_CSS_MAX_WIDTH__ANGLE: C2RustUnnamed_41 = 316;
pub const LXB_CSS_MAX_WIDTH__NUMBER: C2RustUnnamed_41 = 264;
pub const LXB_CSS_MAX_WIDTH__PERCENTAGE: C2RustUnnamed_41 = 21;
pub const LXB_CSS_MAX_WIDTH__LENGTH: C2RustUnnamed_41 = 20;
pub const LXB_CSS_MAX_WIDTH_MAX_CONTENT: C2RustUnnamed_41 = 315;
pub const LXB_CSS_MAX_WIDTH_MIN_CONTENT: C2RustUnnamed_41 = 314;
pub const LXB_CSS_MAX_WIDTH_NONE: C2RustUnnamed_41 = 31;
pub type C2RustUnnamed_42 = ::core::ffi::c_uint;
pub const LXB_CSS_MIN_HEIGHT__ANGLE: C2RustUnnamed_42 = 316;
pub const LXB_CSS_MIN_HEIGHT__NUMBER: C2RustUnnamed_42 = 264;
pub const LXB_CSS_MIN_HEIGHT__PERCENTAGE: C2RustUnnamed_42 = 21;
pub const LXB_CSS_MIN_HEIGHT__LENGTH: C2RustUnnamed_42 = 20;
pub const LXB_CSS_MIN_HEIGHT_MAX_CONTENT: C2RustUnnamed_42 = 315;
pub const LXB_CSS_MIN_HEIGHT_MIN_CONTENT: C2RustUnnamed_42 = 314;
pub const LXB_CSS_MIN_HEIGHT_AUTO: C2RustUnnamed_42 = 12;
pub type C2RustUnnamed_43 = ::core::ffi::c_uint;
pub const LXB_CSS_MIN_WIDTH__ANGLE: C2RustUnnamed_43 = 316;
pub const LXB_CSS_MIN_WIDTH__NUMBER: C2RustUnnamed_43 = 264;
pub const LXB_CSS_MIN_WIDTH__PERCENTAGE: C2RustUnnamed_43 = 21;
pub const LXB_CSS_MIN_WIDTH__LENGTH: C2RustUnnamed_43 = 20;
pub const LXB_CSS_MIN_WIDTH_MAX_CONTENT: C2RustUnnamed_43 = 315;
pub const LXB_CSS_MIN_WIDTH_MIN_CONTENT: C2RustUnnamed_43 = 314;
pub const LXB_CSS_MIN_WIDTH_AUTO: C2RustUnnamed_43 = 12;
pub type C2RustUnnamed_44 = ::core::ffi::c_uint;
pub const LXB_CSS_OPACITY__PERCENTAGE: C2RustUnnamed_44 = 21;
pub const LXB_CSS_OPACITY__NUMBER: C2RustUnnamed_44 = 264;
pub type C2RustUnnamed_45 = ::core::ffi::c_uint;
pub const LXB_CSS_ORDER__INTEGER: C2RustUnnamed_45 = 273;
pub type C2RustUnnamed_46 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_BLOCK_AUTO: C2RustUnnamed_46 = 12;
pub const LXB_CSS_OVERFLOW_BLOCK_SCROLL: C2RustUnnamed_46 = 323;
pub const LXB_CSS_OVERFLOW_BLOCK_CLIP: C2RustUnnamed_46 = 322;
pub const LXB_CSS_OVERFLOW_BLOCK_HIDDEN: C2RustUnnamed_46 = 32;
pub const LXB_CSS_OVERFLOW_BLOCK_VISIBLE: C2RustUnnamed_46 = 321;
pub type C2RustUnnamed_47 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_INLINE_AUTO: C2RustUnnamed_47 = 12;
pub const LXB_CSS_OVERFLOW_INLINE_SCROLL: C2RustUnnamed_47 = 323;
pub const LXB_CSS_OVERFLOW_INLINE_CLIP: C2RustUnnamed_47 = 322;
pub const LXB_CSS_OVERFLOW_INLINE_HIDDEN: C2RustUnnamed_47 = 32;
pub const LXB_CSS_OVERFLOW_INLINE_VISIBLE: C2RustUnnamed_47 = 321;
pub type C2RustUnnamed_48 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_WRAP_ANYWHERE: C2RustUnnamed_48 = 320;
pub const LXB_CSS_OVERFLOW_WRAP_BREAK_WORD: C2RustUnnamed_48 = 324;
pub const LXB_CSS_OVERFLOW_WRAP_NORMAL: C2RustUnnamed_48 = 298;
pub type C2RustUnnamed_49 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_X_AUTO: C2RustUnnamed_49 = 12;
pub const LXB_CSS_OVERFLOW_X_SCROLL: C2RustUnnamed_49 = 323;
pub const LXB_CSS_OVERFLOW_X_CLIP: C2RustUnnamed_49 = 322;
pub const LXB_CSS_OVERFLOW_X_HIDDEN: C2RustUnnamed_49 = 32;
pub const LXB_CSS_OVERFLOW_X_VISIBLE: C2RustUnnamed_49 = 321;
pub type C2RustUnnamed_50 = ::core::ffi::c_uint;
pub const LXB_CSS_OVERFLOW_Y_AUTO: C2RustUnnamed_50 = 12;
pub const LXB_CSS_OVERFLOW_Y_SCROLL: C2RustUnnamed_50 = 323;
pub const LXB_CSS_OVERFLOW_Y_CLIP: C2RustUnnamed_50 = 322;
pub const LXB_CSS_OVERFLOW_Y_HIDDEN: C2RustUnnamed_50 = 32;
pub const LXB_CSS_OVERFLOW_Y_VISIBLE: C2RustUnnamed_50 = 321;
pub type C2RustUnnamed_51 = ::core::ffi::c_uint;
pub const LXB_CSS_POSITION_FIXED: C2RustUnnamed_51 = 329;
pub const LXB_CSS_POSITION_STICKY: C2RustUnnamed_51 = 328;
pub const LXB_CSS_POSITION_ABSOLUTE: C2RustUnnamed_51 = 327;
pub const LXB_CSS_POSITION_RELATIVE: C2RustUnnamed_51 = 326;
pub const LXB_CSS_POSITION_STATIC: C2RustUnnamed_51 = 325;
pub type C2RustUnnamed_52 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_JUSTIFY_ALL: C2RustUnnamed_52 = 332;
pub const LXB_CSS_TEXT_ALIGN_MATCH_PARENT: C2RustUnnamed_52 = 331;
pub const LXB_CSS_TEXT_ALIGN_JUSTIFY: C2RustUnnamed_52 = 330;
pub const LXB_CSS_TEXT_ALIGN_CENTER: C2RustUnnamed_52 = 7;
pub const LXB_CSS_TEXT_ALIGN_RIGHT: C2RustUnnamed_52 = 48;
pub const LXB_CSS_TEXT_ALIGN_LEFT: C2RustUnnamed_52 = 47;
pub const LXB_CSS_TEXT_ALIGN_END: C2RustUnnamed_52 = 270;
pub const LXB_CSS_TEXT_ALIGN_START: C2RustUnnamed_52 = 269;
pub type C2RustUnnamed_53 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_ALL_MATCH_PARENT: C2RustUnnamed_53 = 331;
pub const LXB_CSS_TEXT_ALIGN_ALL_JUSTIFY: C2RustUnnamed_53 = 330;
pub const LXB_CSS_TEXT_ALIGN_ALL_CENTER: C2RustUnnamed_53 = 7;
pub const LXB_CSS_TEXT_ALIGN_ALL_RIGHT: C2RustUnnamed_53 = 48;
pub const LXB_CSS_TEXT_ALIGN_ALL_LEFT: C2RustUnnamed_53 = 47;
pub const LXB_CSS_TEXT_ALIGN_ALL_END: C2RustUnnamed_53 = 270;
pub const LXB_CSS_TEXT_ALIGN_ALL_START: C2RustUnnamed_53 = 269;
pub type C2RustUnnamed_54 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ALIGN_LAST_MATCH_PARENT: C2RustUnnamed_54 = 331;
pub const LXB_CSS_TEXT_ALIGN_LAST_JUSTIFY: C2RustUnnamed_54 = 330;
pub const LXB_CSS_TEXT_ALIGN_LAST_CENTER: C2RustUnnamed_54 = 7;
pub const LXB_CSS_TEXT_ALIGN_LAST_RIGHT: C2RustUnnamed_54 = 48;
pub const LXB_CSS_TEXT_ALIGN_LAST_LEFT: C2RustUnnamed_54 = 47;
pub const LXB_CSS_TEXT_ALIGN_LAST_END: C2RustUnnamed_54 = 270;
pub const LXB_CSS_TEXT_ALIGN_LAST_START: C2RustUnnamed_54 = 269;
pub const LXB_CSS_TEXT_ALIGN_LAST_AUTO: C2RustUnnamed_54 = 12;
pub type C2RustUnnamed_55 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_DIGITS: C2RustUnnamed_55 = 334;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_ALL: C2RustUnnamed_55 = 333;
pub const LXB_CSS_TEXT_COMBINE_UPRIGHT_NONE: C2RustUnnamed_55 = 31;
pub type C2RustUnnamed_56 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_DECORATION_LINE_BLINK: C2RustUnnamed_56 = 338;
pub const LXB_CSS_TEXT_DECORATION_LINE_LINE_THROUGH: C2RustUnnamed_56 = 337;
pub const LXB_CSS_TEXT_DECORATION_LINE_OVERLINE: C2RustUnnamed_56 = 336;
pub const LXB_CSS_TEXT_DECORATION_LINE_UNDERLINE: C2RustUnnamed_56 = 335;
pub const LXB_CSS_TEXT_DECORATION_LINE_NONE: C2RustUnnamed_56 = 31;
pub type C2RustUnnamed_57 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_DECORATION_STYLE_WAVY: C2RustUnnamed_57 = 339;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DASHED: C2RustUnnamed_57 = 34;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DOTTED: C2RustUnnamed_57 = 33;
pub const LXB_CSS_TEXT_DECORATION_STYLE_DOUBLE: C2RustUnnamed_57 = 36;
pub const LXB_CSS_TEXT_DECORATION_STYLE_SOLID: C2RustUnnamed_57 = 35;
pub type C2RustUnnamed_58 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_JUSTIFY_INTER_CHARACTER: C2RustUnnamed_58 = 342;
pub const LXB_CSS_TEXT_JUSTIFY_INTER_WORD: C2RustUnnamed_58 = 341;
pub const LXB_CSS_TEXT_JUSTIFY_NONE: C2RustUnnamed_58 = 31;
pub const LXB_CSS_TEXT_JUSTIFY_AUTO: C2RustUnnamed_58 = 12;
pub type C2RustUnnamed_59 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_ORIENTATION_SIDEWAYS: C2RustUnnamed_59 = 345;
pub const LXB_CSS_TEXT_ORIENTATION_UPRIGHT: C2RustUnnamed_59 = 344;
pub const LXB_CSS_TEXT_ORIENTATION_MIXED: C2RustUnnamed_59 = 343;
pub type C2RustUnnamed_60 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_OVERFLOW_ELLIPSIS: C2RustUnnamed_60 = 346;
pub const LXB_CSS_TEXT_OVERFLOW_CLIP: C2RustUnnamed_60 = 322;
pub type C2RustUnnamed_61 = ::core::ffi::c_uint;
pub const LXB_CSS_TEXT_TRANSFORM_FULL_SIZE_KANA: C2RustUnnamed_61 = 351;
pub const LXB_CSS_TEXT_TRANSFORM_FULL_WIDTH: C2RustUnnamed_61 = 350;
pub const LXB_CSS_TEXT_TRANSFORM_LOWERCASE: C2RustUnnamed_61 = 349;
pub const LXB_CSS_TEXT_TRANSFORM_UPPERCASE: C2RustUnnamed_61 = 348;
pub const LXB_CSS_TEXT_TRANSFORM_CAPITALIZE: C2RustUnnamed_61 = 347;
pub const LXB_CSS_TEXT_TRANSFORM_NONE: C2RustUnnamed_61 = 31;
pub type C2RustUnnamed_62 = ::core::ffi::c_uint;
pub const LXB_CSS_UNICODE_BIDI_PLAINTEXT: C2RustUnnamed_62 = 356;
pub const LXB_CSS_UNICODE_BIDI_ISOLATE_OVERRIDE: C2RustUnnamed_62 = 355;
pub const LXB_CSS_UNICODE_BIDI_BIDI_OVERRIDE: C2RustUnnamed_62 = 354;
pub const LXB_CSS_UNICODE_BIDI_ISOLATE: C2RustUnnamed_62 = 353;
pub const LXB_CSS_UNICODE_BIDI_EMBED: C2RustUnnamed_62 = 352;
pub const LXB_CSS_UNICODE_BIDI_NORMAL: C2RustUnnamed_62 = 298;
pub type C2RustUnnamed_63 = ::core::ffi::c_uint;
pub const LXB_CSS_VISIBILITY_COLLAPSE: C2RustUnnamed_63 = 357;
pub const LXB_CSS_VISIBILITY_HIDDEN: C2RustUnnamed_63 = 32;
pub const LXB_CSS_VISIBILITY_VISIBLE: C2RustUnnamed_63 = 321;
pub type C2RustUnnamed_64 = ::core::ffi::c_uint;
pub const LXB_CSS_WHITE_SPACE_PRE_LINE: C2RustUnnamed_64 = 361;
pub const LXB_CSS_WHITE_SPACE_BREAK_SPACES: C2RustUnnamed_64 = 360;
pub const LXB_CSS_WHITE_SPACE_PRE_WRAP: C2RustUnnamed_64 = 359;
pub const LXB_CSS_WHITE_SPACE_NOWRAP: C2RustUnnamed_64 = 265;
pub const LXB_CSS_WHITE_SPACE_PRE: C2RustUnnamed_64 = 358;
pub const LXB_CSS_WHITE_SPACE_NORMAL: C2RustUnnamed_64 = 298;
pub type C2RustUnnamed_65 = ::core::ffi::c_uint;
pub const LXB_CSS_WIDTH__ANGLE: C2RustUnnamed_65 = 316;
pub const LXB_CSS_WIDTH__NUMBER: C2RustUnnamed_65 = 264;
pub const LXB_CSS_WIDTH__PERCENTAGE: C2RustUnnamed_65 = 21;
pub const LXB_CSS_WIDTH__LENGTH: C2RustUnnamed_65 = 20;
pub const LXB_CSS_WIDTH_MAX_CONTENT: C2RustUnnamed_65 = 315;
pub const LXB_CSS_WIDTH_MIN_CONTENT: C2RustUnnamed_65 = 314;
pub const LXB_CSS_WIDTH_AUTO: C2RustUnnamed_65 = 12;
pub type C2RustUnnamed_66 = ::core::ffi::c_uint;
pub const LXB_CSS_WORD_BREAK_BREAK_WORD: C2RustUnnamed_66 = 324;
pub const LXB_CSS_WORD_BREAK_BREAK_ALL: C2RustUnnamed_66 = 363;
pub const LXB_CSS_WORD_BREAK_KEEP_ALL: C2RustUnnamed_66 = 362;
pub const LXB_CSS_WORD_BREAK_NORMAL: C2RustUnnamed_66 = 298;
pub type C2RustUnnamed_67 = ::core::ffi::c_uint;
pub const LXB_CSS_WORD_SPACING__LENGTH: C2RustUnnamed_67 = 20;
pub const LXB_CSS_WORD_SPACING_NORMAL: C2RustUnnamed_67 = 298;
pub type C2RustUnnamed_68 = ::core::ffi::c_uint;
pub const LXB_CSS_WORD_WRAP_ANYWHERE: C2RustUnnamed_68 = 320;
pub const LXB_CSS_WORD_WRAP_BREAK_WORD: C2RustUnnamed_68 = 324;
pub const LXB_CSS_WORD_WRAP_NORMAL: C2RustUnnamed_68 = 298;
pub type C2RustUnnamed_69 = ::core::ffi::c_uint;
pub const LXB_CSS_WRAP_FLOW_CLEAR: C2RustUnnamed_69 = 367;
pub const LXB_CSS_WRAP_FLOW_MAXIMUM: C2RustUnnamed_69 = 366;
pub const LXB_CSS_WRAP_FLOW_MINIMUM: C2RustUnnamed_69 = 365;
pub const LXB_CSS_WRAP_FLOW_END: C2RustUnnamed_69 = 270;
pub const LXB_CSS_WRAP_FLOW_START: C2RustUnnamed_69 = 269;
pub const LXB_CSS_WRAP_FLOW_BOTH: C2RustUnnamed_69 = 364;
pub const LXB_CSS_WRAP_FLOW_AUTO: C2RustUnnamed_69 = 12;
pub type C2RustUnnamed_70 = ::core::ffi::c_uint;
pub const LXB_CSS_WRAP_THROUGH_NONE: C2RustUnnamed_70 = 31;
pub const LXB_CSS_WRAP_THROUGH_WRAP: C2RustUnnamed_70 = 266;
pub type C2RustUnnamed_71 = ::core::ffi::c_uint;
pub const LXB_CSS_WRITING_MODE_SIDEWAYS_LR: C2RustUnnamed_71 = 372;
pub const LXB_CSS_WRITING_MODE_SIDEWAYS_RL: C2RustUnnamed_71 = 371;
pub const LXB_CSS_WRITING_MODE_VERTICAL_LR: C2RustUnnamed_71 = 370;
pub const LXB_CSS_WRITING_MODE_VERTICAL_RL: C2RustUnnamed_71 = 369;
pub const LXB_CSS_WRITING_MODE_HORIZONTAL_TB: C2RustUnnamed_71 = 368;
pub type C2RustUnnamed_72 = ::core::ffi::c_uint;
pub const LXB_CSS_Z_INDEX__INTEGER: C2RustUnnamed_72 = 273;
pub const LXB_CSS_Z_INDEX_AUTO: C2RustUnnamed_72 = 12;
pub type lxb_css_property_min_width_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_min_height_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_max_width_t = lxb_css_value_length_percentage_t;
pub type lxb_css_property_max_height_t = lxb_css_value_length_percentage_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
static mut str_ws: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_0: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_1: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_2: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_3: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_4: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_5: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_6: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_7: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_comma: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_o: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_cm: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_c: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_8: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_9: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_10: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut str_ws_11: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut lxb_css_property_data: [lxb_css_entry_data_t; 103] = unsafe {
    [
        lxb_css_entry_data_t {
            name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state__undef
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property__undef_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property__undef_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property__undef_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: ::core::ptr::null::<::core::ffi::c_void>()
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"#\xD1\x81ustom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY__CUSTOM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state__custom
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property__custom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property__custom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property__custom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: LXB_CSS_PROPERTY__CUSTOM as ::core::ffi::c_int as uintptr_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"align-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_ALIGN_CONTENT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_align_content
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_align_content_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_align_content_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_align_content_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_align_content_t {
                type_0: 10,
            } as *const lxb_css_property_align_content_t
                as *mut lxb_css_property_align_content_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"align-items\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_ALIGN_ITEMS as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_align_items
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_align_items_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_align_items_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_align_items_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_align_items_t {
                type_0: 10,
            } as *const lxb_css_property_align_items_t
                as *mut lxb_css_property_align_items_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"align-self\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_ALIGN_SELF as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_align_self
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_align_self_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_align_self_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_align_self_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_align_self_t {
                type_0: 12,
            } as *const lxb_css_property_align_self_t
                as *mut lxb_css_property_align_self_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"alignment-baseline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 18 as size_t,
            unique: LXB_CSS_PROPERTY_ALIGNMENT_BASELINE as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_alignment_baseline
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_alignment_baseline_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_alignment_baseline_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_alignment_baseline_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_alignment_baseline_t {
                type_0: 11,
            } as *const lxb_css_property_alignment_baseline_t
                as *mut lxb_css_property_alignment_baseline_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"background-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 16 as size_t,
            unique: LXB_CSS_PROPERTY_BACKGROUND_COLOR as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_background_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_background_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_background_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_background_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 50,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_background_color_t
                as *mut lxb_css_property_background_color_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"baseline-shift\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_BASELINE_SHIFT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_baseline_shift
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_baseline_shift_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_baseline_shift_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_baseline_shift_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 264,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_baseline_shift_t
                as *mut lxb_css_property_baseline_shift_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"baseline-source\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_BASELINE_SOURCE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_baseline_source
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_baseline_source_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_baseline_source_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_baseline_source_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_source_t {
                type_0: 12,
            } as *const lxb_css_property_baseline_source_t
                as *mut lxb_css_property_baseline_source_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_border_left_t {
                style: 31,
                width: lxb_css_value_length_type_t {
                    type_0: LXB_CSS_BORDER_MEDIUM as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_border_t as *mut lxb_css_property_border_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_BOTTOM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border_bottom
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_bottom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_bottom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_bottom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_border_left_t {
                style: 31,
                width: lxb_css_value_length_type_t {
                    type_0: LXB_CSS_BORDER_MEDIUM as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_border_bottom_t
                as *mut lxb_css_property_border_bottom_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-bottom-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 19 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_BOTTOM_COLOR as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_border_bottom_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_bottom_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_bottom_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_bottom_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_border_bottom_color_t
                as *mut lxb_css_property_border_bottom_color_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_LEFT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border_left
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_left_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_left_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_left_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_border_left_t {
                style: 31,
                width: lxb_css_value_length_type_t {
                    type_0: LXB_CSS_BORDER_MEDIUM as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_border_left_t
                as *mut lxb_css_property_border_left_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-left-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 17 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_LEFT_COLOR as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_border_left_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_left_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_left_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_left_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_border_left_color_t
                as *mut lxb_css_property_border_left_color_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_RIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border_right
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_right_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_right_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_right_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_border_left_t {
                style: 31,
                width: lxb_css_value_length_type_t {
                    type_0: LXB_CSS_BORDER_MEDIUM as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_border_right_t
                as *mut lxb_css_property_border_right_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-right-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 18 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_RIGHT_COLOR as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_border_right_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_right_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_right_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_right_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_border_right_color_t
                as *mut lxb_css_property_border_right_color_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_TOP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border_top
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_top_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_top_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_top_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_border_left_t {
                style: 31,
                width: lxb_css_value_length_type_t {
                    type_0: LXB_CSS_BORDER_MEDIUM as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_border_top_t
                as *mut lxb_css_property_border_top_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"border-top-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 16 as size_t,
            unique: LXB_CSS_PROPERTY_BORDER_TOP_COLOR as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_border_top_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_border_top_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_border_top_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_border_top_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_border_top_color_t
                as *mut lxb_css_property_border_top_color_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_PROPERTY_BOTTOM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_bottom
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_bottom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_bottom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_bottom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_bottom_t as *mut lxb_css_property_bottom_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"box-sizing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_BOX_SIZING as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_box_sizing
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_box_sizing_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_box_sizing_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_box_sizing_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_box_sizing_t {
                type_0: 41,
            } as *const lxb_css_property_box_sizing_t
                as *mut lxb_css_property_box_sizing_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"clear\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_CLEAR as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_clear
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_clear_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_clear_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_clear_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_clear_t {
                type_0: 31,
            } as *const lxb_css_property_clear_t as *mut lxb_css_property_clear_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_COLOR as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_value_color_t as *mut lxb_css_value_color_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"direction\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_DIRECTION as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_direction
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_direction_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_direction_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_direction_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_direction_t {
                type_0: 229,
            } as *const lxb_css_property_direction_t as *mut lxb_css_property_direction_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"display\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY_DISPLAY as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_display
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_display_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_display_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_display_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_display_t {
                a: 232,
                b: 0,
                c: 0,
            } as *const lxb_css_property_display_t as *mut lxb_css_property_display_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"dominant-baseline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 17 as size_t,
            unique: LXB_CSS_PROPERTY_DOMINANT_BASELINE as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_dominant_baseline
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_dominant_baseline_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_dominant_baseline_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_dominant_baseline_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_dominant_baseline_t {
                type_0: 12,
            } as *const lxb_css_property_dominant_baseline_t
                as *mut lxb_css_property_dominant_baseline_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 4 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_t {
                type_0: 0,
                grow: lxb_css_property_flex_shrink_t {
                    type_0: LXB_CSS_FLEX_GROW__NUMBER as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    number: lxb_css_value_percentage_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                    },
                },
                shrink: lxb_css_property_flex_shrink_t {
                    type_0: LXB_CSS_FLEX_SHRINK__NUMBER as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    number: lxb_css_value_percentage_t {
                        num: 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                    },
                },
                basis: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_WIDTH_AUTO as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
            } as *const lxb_css_property_flex_t as *mut lxb_css_property_flex_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-basis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_BASIS as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_basis
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_basis_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_basis_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_basis_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_flex_basis_t
                as *mut lxb_css_property_flex_basis_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-direction\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_DIRECTION as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_direction
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_direction_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_direction_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_direction_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_direction_t {
                type_0: 260,
            } as *const lxb_css_property_flex_direction_t
                as *mut lxb_css_property_flex_direction_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-flow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_FLOW as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_flow
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_flow_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_flow_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_flow_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_flow_t {
                type_direction: 260,
                wrap: 265,
            } as *const lxb_css_property_flex_flow_t as *mut lxb_css_property_flex_flow_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-grow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_GROW as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_grow
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_grow_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_grow_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_grow_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_shrink_t {
                type_0: 264,
                number: lxb_css_value_percentage_t {
                    num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                    is_float: false_0 != 0,
                },
            } as *const lxb_css_property_flex_grow_t as *mut lxb_css_property_flex_grow_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-shrink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_SHRINK as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_shrink
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_shrink_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_shrink_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_shrink_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_shrink_t {
                type_0: 264,
                number: lxb_css_value_percentage_t {
                    num: 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                    is_float: false_0 != 0,
                },
            } as *const lxb_css_property_flex_shrink_t
                as *mut lxb_css_property_flex_shrink_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"flex-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_FLEX_WRAP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_flex_wrap
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_flex_wrap_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_flex_wrap_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_flex_wrap_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_wrap_t {
                type_0: 265,
            } as *const lxb_css_property_flex_wrap_t as *mut lxb_css_property_flex_wrap_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_FLOAT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_float
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_float_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_float_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_float_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_float_t {
                type_0: 31,
                length: lxb_css_value_length_type_t {
                    type_0: 0,
                    length: lxb_css_value_length_t {
                        num: 0.,
                        is_float: false,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
                snap_type: 0,
            } as *const lxb_css_property_float_t as *mut lxb_css_property_float_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"float-defer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_FLOAT_DEFER as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_float_defer
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_float_defer_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_float_defer_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_float_defer_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_z_index_t {
                type_0: 31,
                integer: lxb_css_value_integer_t { num: 0 },
            } as *const lxb_css_property_float_defer_t
                as *mut lxb_css_property_float_defer_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"float-offset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_FLOAT_OFFSET as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_float_offset
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_float_offset_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_float_offset_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_float_offset_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 264,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_float_offset_t
                as *mut lxb_css_property_float_offset_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"float-reference\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_FLOAT_REFERENCE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_float_reference
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_float_reference_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_float_reference_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_float_reference_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_float_reference_t {
                type_0: 232,
            } as *const lxb_css_property_float_reference_t
                as *mut lxb_css_property_float_reference_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"font-family\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_FONT_FAMILY as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_font_family
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_font_family_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_font_family_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_font_family_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: NULL,
        },
        lxb_css_entry_data_t {
            name: b"font-size\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_FONT_SIZE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_font_size
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_font_size_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_font_size_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_font_size_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_font_size_t {
                type_0: 29,
                length: lxb_css_property_baseline_shift_t {
                    type_0: 0,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0.,
                            is_float: false,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
            } as *const lxb_css_property_font_size_t as *mut lxb_css_property_font_size_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"font-stretch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_FONT_STRETCH as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_font_stretch
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_font_stretch_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_font_stretch_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_font_stretch_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_value_percentage_type_t {
                type_0: 298,
                percentage: lxb_css_value_percentage_t {
                    num: 0.,
                    is_float: false,
                },
            } as *const lxb_css_property_font_stretch_t
                as *mut lxb_css_property_font_stretch_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"font-style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_FONT_STYLE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_font_style
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_font_style_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_font_style_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_font_style_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_font_style_t {
                type_0: 298,
                angle: lxb_css_value_angle_t {
                    num: 0.,
                    is_float: false,
                    unit: 0 as lxb_css_unit_angle_t,
                },
            } as *const lxb_css_property_font_style_t
                as *mut lxb_css_property_font_style_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"font-weight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_FONT_WEIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_font_weight
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_font_weight_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_font_weight_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_font_weight_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_flex_shrink_t {
                type_0: 298,
                number: lxb_css_value_percentage_t {
                    num: 0.,
                    is_float: false,
                },
            } as *const lxb_css_property_font_weight_t
                as *mut lxb_css_property_font_weight_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"hanging-punctuation\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 19 as size_t,
            unique: LXB_CSS_PROPERTY_HANGING_PUNCTUATION as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_hanging_punctuation
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_hanging_punctuation_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_hanging_punctuation_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_hanging_punctuation_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_hanging_punctuation_t {
                type_first: 31,
                force_allow: 0,
                last: 0,
            } as *const lxb_css_property_hanging_punctuation_t
                as *mut lxb_css_property_hanging_punctuation_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_PROPERTY_HEIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_height
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_height_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_height_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_height_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_height_t as *mut lxb_css_property_height_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"hyphens\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY_HYPHENS as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_hyphens
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_hyphens_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_hyphens_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_hyphens_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_hyphens_t {
                type_0: 317,
            } as *const lxb_css_property_hyphens_t as *mut lxb_css_property_hyphens_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"inset-block-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_INSET_BLOCK_END as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_inset_block_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_inset_block_end_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_inset_block_end_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_inset_block_end_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_inset_block_end_t
                as *mut lxb_css_property_inset_block_end_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"inset-block-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 17 as size_t,
            unique: LXB_CSS_PROPERTY_INSET_BLOCK_START as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_inset_block_start
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_inset_block_start_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_inset_block_start_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_inset_block_start_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_inset_block_start_t
                as *mut lxb_css_property_inset_block_start_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"inset-inline-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 16 as size_t,
            unique: LXB_CSS_PROPERTY_INSET_INLINE_END as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_inset_inline_end
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_inset_inline_end_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_inset_inline_end_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_inset_inline_end_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_inset_inline_end_t
                as *mut lxb_css_property_inset_inline_end_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"inset-inline-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 18 as size_t,
            unique: LXB_CSS_PROPERTY_INSET_INLINE_START as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_inset_inline_start
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_inset_inline_start_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_inset_inline_start_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_inset_inline_start_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_inset_inline_start_t
                as *mut lxb_css_property_inset_inline_start_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"justify-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_JUSTIFY_CONTENT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_justify_content
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_justify_content_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_justify_content_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_justify_content_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_justify_content_t {
                type_0: 5,
            } as *const lxb_css_property_justify_content_t
                as *mut lxb_css_property_justify_content_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 4 as size_t,
            unique: LXB_CSS_PROPERTY_LEFT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_left
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_left_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_left_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_left_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_left_t as *mut lxb_css_property_left_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"letter-spacing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_LETTER_SPACING as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_letter_spacing
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_letter_spacing_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_letter_spacing_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_letter_spacing_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_value_length_type_t {
                type_0: 298,
                length: lxb_css_value_length_t {
                    num: 0.,
                    is_float: false,
                    unit: LXB_CSS_UNIT__UNDEF,
                },
            } as *const lxb_css_property_letter_spacing_t
                as *mut lxb_css_property_letter_spacing_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"line-break\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_LINE_BREAK as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_line_break
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_line_break_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_line_break_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_line_break_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_line_break_t {
                type_0: 12,
            } as *const lxb_css_property_line_break_t
                as *mut lxb_css_property_line_break_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"line-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_LINE_HEIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_line_height
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_line_height_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_line_height_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_line_height_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_line_height_t {
                type_0: 298,
                u: C2RustUnnamed_4 {
                    number: lxb_css_value_percentage_t {
                        num: 0.,
                        is_float: false,
                    },
                },
            } as *const lxb_css_property_line_height_t
                as *mut lxb_css_property_line_height_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"margin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 6 as size_t,
            unique: LXB_CSS_PROPERTY_MARGIN as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_margin
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_margin_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_margin_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_margin_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_margin_t {
                top: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                right: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                bottom: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                left: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
            } as *const lxb_css_property_margin_t as *mut lxb_css_property_margin_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"margin-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_MARGIN_BOTTOM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_margin_bottom
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_margin_bottom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_margin_bottom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_margin_bottom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_margin_bottom_t
                as *mut lxb_css_property_margin_bottom_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"margin-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_MARGIN_LEFT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_margin_left
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_margin_left_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_margin_left_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_margin_left_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_margin_left_t
                as *mut lxb_css_property_margin_left_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"margin-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_MARGIN_RIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_margin_right
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_margin_right_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_margin_right_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_margin_right_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_margin_right_t
                as *mut lxb_css_property_margin_right_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"margin-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_MARGIN_TOP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_margin_top
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_margin_top_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_margin_top_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_margin_top_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_margin_top_t
                as *mut lxb_css_property_margin_top_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"max-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_MAX_HEIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_max_height
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_max_height_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_max_height_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_max_height_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 31,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_max_height_t
                as *mut lxb_css_property_max_height_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"max-width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_MAX_WIDTH as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_max_width
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_max_width_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_max_width_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_max_width_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 31,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_max_width_t as *mut lxb_css_property_max_width_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"min-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_MIN_HEIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_min_height
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_min_height_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_min_height_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_min_height_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_min_height_t
                as *mut lxb_css_property_min_height_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"min-width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_MIN_WIDTH as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_min_width
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_min_width_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_min_width_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_min_width_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_min_width_t as *mut lxb_css_property_min_width_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"opacity\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY_OPACITY as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_opacity
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_opacity_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_opacity_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_opacity_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_value_number_percentage_t {
                type_0: 264,
                u: C2RustUnnamed_2 {
                    number: lxb_css_value_percentage_t {
                        num: 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                    },
                },
            } as *const lxb_css_property_opacity_t as *mut lxb_css_property_opacity_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"order\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_ORDER as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_order
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_order_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_order_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_order_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_z_index_t {
                type_0: 273,
                integer: lxb_css_value_integer_t {
                    num: 0 as ::core::ffi::c_long,
                },
            } as *const lxb_css_property_order_t as *mut lxb_css_property_order_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"overflow-block\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_OVERFLOW_BLOCK as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_overflow_block
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_overflow_block_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_overflow_block_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_overflow_block_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_overflow_block_t {
                type_0: 321,
            } as *const lxb_css_property_overflow_block_t
                as *mut lxb_css_property_overflow_block_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"overflow-inline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_OVERFLOW_INLINE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_overflow_inline
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_overflow_inline_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_overflow_inline_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_overflow_inline_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_overflow_inline_t {
                type_0: 321,
            } as *const lxb_css_property_overflow_inline_t
                as *mut lxb_css_property_overflow_inline_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"overflow-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_OVERFLOW_WRAP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_overflow_wrap
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_overflow_wrap_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_overflow_wrap_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_overflow_wrap_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_overflow_wrap_t {
                type_0: 298,
            } as *const lxb_css_property_overflow_wrap_t
                as *mut lxb_css_property_overflow_wrap_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"overflow-x\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_OVERFLOW_X as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_overflow_x
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_overflow_x_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_overflow_x_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_overflow_x_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_overflow_x_t {
                type_0: 321,
            } as *const lxb_css_property_overflow_x_t
                as *mut lxb_css_property_overflow_x_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"overflow-y\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_OVERFLOW_Y as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_overflow_y
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_overflow_y_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_overflow_y_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_overflow_y_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_overflow_y_t {
                type_0: 321,
            } as *const lxb_css_property_overflow_y_t
                as *mut lxb_css_property_overflow_y_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"padding\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY_PADDING as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_padding
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_padding_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_padding_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_padding_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_padding_t {
                top: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                right: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                bottom: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                left: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
            } as *const lxb_css_property_padding_t as *mut lxb_css_property_padding_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"padding-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_PADDING_BOTTOM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_padding_bottom
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_padding_bottom_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_padding_bottom_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_padding_bottom_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_padding_bottom_t
                as *mut lxb_css_property_padding_bottom_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"padding-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_PADDING_LEFT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_padding_left
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_padding_left_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_padding_left_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_padding_left_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_padding_left_t
                as *mut lxb_css_property_padding_left_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"padding-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_PADDING_RIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_padding_right
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_padding_right_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_padding_right_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_padding_right_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_padding_right_t
                as *mut lxb_css_property_padding_right_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"padding-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_PADDING_TOP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_padding_top
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_padding_top_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_padding_top_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_padding_top_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 20,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_padding_top_t
                as *mut lxb_css_property_padding_top_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"position\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 8 as size_t,
            unique: LXB_CSS_PROPERTY_POSITION as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_position
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_position_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_position_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_position_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_position_t {
                type_0: 325,
            } as *const lxb_css_property_position_t as *mut lxb_css_property_position_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_RIGHT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_right
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_right_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_right_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_right_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_right_t as *mut lxb_css_property_right_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"tab-size\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 8 as size_t,
            unique: LXB_CSS_PROPERTY_TAB_SIZE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_tab_size
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_tab_size_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_tab_size_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_tab_size_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_tab_size_t {
                type_0: 264,
                u: C2RustUnnamed_7 {
                    number: lxb_css_value_percentage_t {
                        num: 8 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                    },
                },
            } as *const lxb_css_property_tab_size_t as *mut lxb_css_property_tab_size_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-align\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_ALIGN as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_align
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_align_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_align_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_align_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_align_t {
                type_0: 269,
            } as *const lxb_css_property_text_align_t
                as *mut lxb_css_property_text_align_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-align-all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_ALIGN_ALL as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_align_all
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_align_all_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_align_all_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_align_all_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_align_all_t {
                type_0: 269,
            } as *const lxb_css_property_text_align_all_t
                as *mut lxb_css_property_text_align_all_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-align-last\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_ALIGN_LAST as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_align_last
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_align_last_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_align_last_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_align_last_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_align_last_t {
                type_0: 12,
            } as *const lxb_css_property_text_align_last_t
                as *mut lxb_css_property_text_align_last_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-combine-upright\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 20 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_COMBINE_UPRIGHT as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_text_combine_upright
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_combine_upright_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_combine_upright_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_combine_upright_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_combine_upright_t {
                type_0: 31,
                digits: lxb_css_value_integer_t { num: 0 },
            } as *const lxb_css_property_text_combine_upright_t
                as *mut lxb_css_property_text_combine_upright_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-decoration\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 15 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_DECORATION as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_decoration
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_decoration_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_decoration_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_decoration_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_t {
                line: lxb_css_property_text_decoration_line_t {
                    type_0: LXB_CSS_TEXT_DECORATION_LINE_NONE as ::core::ffi::c_int
                        as lxb_css_text_decoration_line_type_t,
                    underline: 0,
                    overline: 0,
                    line_through: 0,
                    blink: 0,
                },
                style: lxb_css_property_text_decoration_style_t {
                    type_0: LXB_CSS_TEXT_DECORATION_STYLE_SOLID as ::core::ffi::c_int
                        as lxb_css_text_decoration_style_type_t,
                },
                color: lxb_css_property_text_decoration_color_t {
                    type_0: LXB_CSS_COLOR_CURRENTCOLOR as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_1 {
                        hex: lxb_css_value_color_hex_t {
                            rgba: lxb_css_value_color_hex_rgba_t {
                                r: 0,
                                g: 0,
                                b: 0,
                                a: 0,
                            },
                            type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                        },
                    },
                },
            } as *const lxb_css_property_text_decoration_t
                as *mut lxb_css_property_text_decoration_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-decoration-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 21 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_DECORATION_COLOR as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_text_decoration_color
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_decoration_color_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_decoration_color_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_decoration_color_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_color_t {
                type_0: 49,
                u: C2RustUnnamed_1 {
                    hex: lxb_css_value_color_hex_t {
                        rgba: lxb_css_value_color_hex_rgba_t {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 0,
                        },
                        type_0: LXB_CSS_PROPERTY_COLOR_HEX_TYPE_3,
                    },
                },
            } as *const lxb_css_property_text_decoration_color_t
                as *mut lxb_css_property_text_decoration_color_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-decoration-line\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 20 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_DECORATION_LINE as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_text_decoration_line
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_decoration_line_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_decoration_line_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_decoration_line_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_line_t {
                type_0: 31,
                underline: 0,
                overline: 0,
                line_through: 0,
                blink: 0,
            } as *const lxb_css_property_text_decoration_line_t
                as *mut lxb_css_property_text_decoration_line_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-decoration-style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 21 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_DECORATION_STYLE as ::core::ffi::c_int
                as uintptr_t,
            state: Some(
                lxb_css_property_state_text_decoration_style
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_decoration_style_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_decoration_style_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_decoration_style_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_decoration_style_t {
                type_0: 35,
            } as *const lxb_css_property_text_decoration_style_t
                as *mut lxb_css_property_text_decoration_style_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-indent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_INDENT as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_indent
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_indent_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_indent_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_indent_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_indent_t {
                length: lxb_css_property_baseline_shift_t {
                    type_0: LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int
                        as lxb_css_value_type_t,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                            is_float: false_0 != 0,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
                type_0: 0,
                hanging: 0,
                each_line: 0,
            } as *const lxb_css_property_text_indent_t
                as *mut lxb_css_property_text_indent_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-justify\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_JUSTIFY as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_justify
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_justify_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_justify_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_justify_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_justify_t {
                type_0: 12,
            } as *const lxb_css_property_text_justify_t
                as *mut lxb_css_property_text_justify_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-orientation\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 16 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_ORIENTATION as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_orientation
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_orientation_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_orientation_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_orientation_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_orientation_t {
                type_0: 343,
            } as *const lxb_css_property_text_orientation_t
                as *mut lxb_css_property_text_orientation_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-overflow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 13 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_OVERFLOW as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_overflow
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_overflow_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_overflow_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_overflow_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_overflow_t {
                type_0: 322,
            } as *const lxb_css_property_text_overflow_t
                as *mut lxb_css_property_text_overflow_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"text-transform\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_TEXT_TRANSFORM as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_text_transform
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_text_transform_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_text_transform_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_text_transform_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_text_transform_t {
                type_case: 31,
                full_width: 0,
                full_size_kana: 0,
            } as *const lxb_css_property_text_transform_t
                as *mut lxb_css_property_text_transform_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"top\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            length: 3 as size_t,
            unique: LXB_CSS_PROPERTY_TOP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_top
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_top_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_top_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_top_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_top_t as *mut lxb_css_property_top_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"unicode-bidi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_UNICODE_BIDI as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_unicode_bidi
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_unicode_bidi_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_unicode_bidi_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_unicode_bidi_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_unicode_bidi_t {
                type_0: 298,
            } as *const lxb_css_property_unicode_bidi_t
                as *mut lxb_css_property_unicode_bidi_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"vertical-align\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 14 as size_t,
            unique: LXB_CSS_PROPERTY_VERTICAL_ALIGN as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_vertical_align
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_vertical_align_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_vertical_align_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_vertical_align_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_vertical_align_t {
                type_0: 11,
                alignment: lxb_css_property_alignment_baseline_t {
                    type_0: 0,
                },
                shift: lxb_css_property_baseline_shift_t {
                    type_0: 0,
                    u: C2RustUnnamed_5 {
                        length: lxb_css_value_length_t {
                            num: 0.,
                            is_float: false,
                            unit: LXB_CSS_UNIT__UNDEF,
                        },
                    },
                },
            } as *const lxb_css_property_vertical_align_t
                as *mut lxb_css_property_vertical_align_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"visibility\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_VISIBILITY as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_visibility
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_visibility_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_visibility_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_visibility_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_visibility_t {
                type_0: 321,
            } as *const lxb_css_property_visibility_t
                as *mut lxb_css_property_visibility_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"white-space\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 11 as size_t,
            unique: LXB_CSS_PROPERTY_WHITE_SPACE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_white_space
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_white_space_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_white_space_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_white_space_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_white_space_t {
                type_0: 298,
            } as *const lxb_css_property_white_space_t
                as *mut lxb_css_property_white_space_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 5 as size_t,
            unique: LXB_CSS_PROPERTY_WIDTH as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_width
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_width_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_width_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_width_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_baseline_shift_t {
                type_0: 12,
                u: C2RustUnnamed_5 {
                    length: lxb_css_value_length_t {
                        num: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
                        is_float: false_0 != 0,
                        unit: LXB_CSS_UNIT__UNDEF,
                    },
                },
            } as *const lxb_css_property_width_t as *mut lxb_css_property_width_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"word-break\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 10 as size_t,
            unique: LXB_CSS_PROPERTY_WORD_BREAK as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_word_break
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_word_break_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_word_break_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_word_break_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_word_break_t {
                type_0: 298,
            } as *const lxb_css_property_word_break_t
                as *mut lxb_css_property_word_break_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"word-spacing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_WORD_SPACING as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_word_spacing
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_word_spacing_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_word_spacing_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_word_spacing_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_value_length_type_t {
                type_0: 298,
                length: lxb_css_value_length_t {
                    num: 0.,
                    is_float: false,
                    unit: LXB_CSS_UNIT__UNDEF,
                },
            } as *const lxb_css_property_word_spacing_t
                as *mut lxb_css_property_word_spacing_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"word-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_WORD_WRAP as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_word_wrap
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_word_wrap_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_word_wrap_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_word_wrap_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_word_wrap_t {
                type_0: 298,
            } as *const lxb_css_property_word_wrap_t as *mut lxb_css_property_word_wrap_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"wrap-flow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 9 as size_t,
            unique: LXB_CSS_PROPERTY_WRAP_FLOW as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_wrap_flow
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_wrap_flow_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_wrap_flow_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_wrap_flow_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_wrap_flow_t {
                type_0: 12,
            } as *const lxb_css_property_wrap_flow_t as *mut lxb_css_property_wrap_flow_t
                as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"wrap-through\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_WRAP_THROUGH as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_wrap_through
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_wrap_through_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_wrap_through_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_wrap_through_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_wrap_through_t {
                type_0: 266,
            } as *const lxb_css_property_wrap_through_t
                as *mut lxb_css_property_wrap_through_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"writing-mode\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 12 as size_t,
            unique: LXB_CSS_PROPERTY_WRITING_MODE as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_writing_mode
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_writing_mode_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_writing_mode_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_writing_mode_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_writing_mode_t {
                type_0: 368,
            } as *const lxb_css_property_writing_mode_t
                as *mut lxb_css_property_writing_mode_t as *mut ::core::ffi::c_void,
        },
        lxb_css_entry_data_t {
            name: b"z-index\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
            length: 7 as size_t,
            unique: LXB_CSS_PROPERTY_Z_INDEX as ::core::ffi::c_int as uintptr_t,
            state: Some(
                lxb_css_property_state_z_index
                    as unsafe extern "C" fn(
                        *mut lxb_css_parser_t,
                        *const lxb_css_syntax_token_t,
                        *mut ::core::ffi::c_void,
                    ) -> bool,
            ),
            create: Some(
                lxb_css_property_z_index_create
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                    ) -> *mut ::core::ffi::c_void,
            ),
            destroy: Some(
                lxb_css_property_z_index_destroy
                    as unsafe extern "C" fn(
                        *mut lxb_css_memory_t,
                        *mut ::core::ffi::c_void,
                        bool,
                    ) -> *mut ::core::ffi::c_void,
            ),
            serialize: Some(
                lxb_css_property_z_index_serialize
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        lexbor_serialize_cb_f,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            initial: &lxb_css_property_z_index_t {
                type_0: 12,
                integer: lxb_css_value_integer_t { num: 0 },
            } as *const lxb_css_property_z_index_t as *mut lxb_css_property_z_index_t
                as *mut ::core::ffi::c_void,
        },
    ]
};
static mut lxb_css_property_shs: [lexbor_shs_entry_t; 187] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 187];
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_entry_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_property_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_entry_data_t>();
    }
    return (*entry).value as *const lxb_css_entry_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_by_id(
    mut id: uintptr_t,
) -> *const lxb_css_entry_data_t {
    return (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
        .offset(id as isize) as *const lxb_css_entry_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_initial_by_id(
    mut id: uintptr_t,
) -> *const ::core::ffi::c_void {
    if id >= LXB_CSS_PROPERTY__LAST_ENTRY as ::core::ffi::c_int as uintptr_t {
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    return lxb_css_property_data[id as usize].initial;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut type_0: lxb_css_property_type_t,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    data = lxb_css_property_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return style;
    }
    return (*data)
        .destroy
        .expect("non-null function pointer")(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_serialize(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_property_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    data = lxb_css_property_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    return (*data).serialize.expect("non-null function pointer")(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_serialize_str(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_property_type_t,
    mut mraw: *mut lexbor_mraw_t,
    mut str: *mut lexbor_str_t,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    data = lxb_css_property_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_css_serialize_str_handler(style, str, mraw, (*data).serialize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_serialize_name(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_property_type_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    match type_0 {
        0 => return lxb_css_property__undef_serialize_name(style, cb, ctx),
        1 => return lxb_css_property__custom_serialize_name(style, cb, ctx),
        _ => {}
    }
    data = lxb_css_property_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_serialize_name_str(
    mut style: *const ::core::ffi::c_void,
    mut type_0: lxb_css_property_type_t,
    mut mraw: *mut lexbor_mraw_t,
    mut str: *mut lexbor_str_t,
) -> lxb_status_t {
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    match type_0 {
        0 => {
            return lxb_css_serialize_str_handler(
                style,
                str,
                mraw,
                Some(
                    lxb_css_property__undef_serialize_name
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            lexbor_serialize_cb_f,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
            );
        }
        1 => {
            return lxb_css_serialize_str_handler(
                style,
                str,
                mraw,
                Some(
                    lxb_css_property__custom_serialize_name
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            lexbor_serialize_cb_f,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
            );
        }
        _ => {}
    }
    data = lxb_css_property_by_id(type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
        lexbor_str_init(str, mraw, (*data).length);
        if php_zend_type_core::ptr_is_absent((*str).data.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
    }
    lexbor_str_append(str, mraw, (*data).name, (*data).length);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__undef_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property__undef_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__undef_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        return NULL;
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).mraw, style);
    }
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__undef_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut undef: *const lxb_css_property__undef_t = style
        as *const lxb_css_property__undef_t;
    return cb
        .expect(
            "non-null function pointer",
        )((*undef).value.data, (*undef).value.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__undef_serialize_name(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut undef: *const lxb_css_property__undef_t = style
        as *const lxb_css_property__undef_t;
    let mut data: *const lxb_css_entry_data_t = ::core::ptr::null::<
        lxb_css_entry_data_t,
    >();
    if (*undef).type_0
        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as lxb_css_property_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    data = lxb_css_property_by_id((*undef).type_0 as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    return cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__undef_serialize_value(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut undef: *const lxb_css_property__undef_t = style
        as *const lxb_css_property__undef_t;
    if (*undef).type_0
        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as lxb_css_property_type_t
    {
        return cb
            .expect(
                "non-null function pointer",
            )((*undef).value.data, (*undef).value.length, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__custom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property__custom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__custom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        return NULL;
    }
    if self_destroy {
        return lexbor_mraw_free((*memory).mraw, style);
    }
    return style;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__custom_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut custom: *const lxb_css_property__custom_t = style
        as *const lxb_css_property__custom_t;
    if php_zend_type_core::ptr_is_absent((*custom).value.data.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return cb
        .expect(
            "non-null function pointer",
        )((*custom).value.data, (*custom).value.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__custom_serialize_name(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut custom: *const lxb_css_property__custom_t = style
        as *const lxb_css_property__custom_t;
    return cb
        .expect(
            "non-null function pointer",
        )((*custom).name.data, (*custom).name.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property__custom_serialize_value(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut custom: *const lxb_css_property__custom_t = style
        as *const lxb_css_property__custom_t;
    if php_zend_type_core::ptr_is_absent((*custom).value.data.is_null()) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return cb
        .expect(
            "non-null function pointer",
        )((*custom).value.data, (*custom).value.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_display_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_display_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_display_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_display_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut data: *const lxb_css_data_t = ::core::ptr::null::<lxb_css_data_t>();
    let mut display: *const lxb_css_property_display_t = property
        as *const lxb_css_property_display_t;
    data = lxb_css_value_by_id((*display).a as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*display).b
        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as lxb_css_display_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb
        .expect("non-null function pointer")(str_ws_10.data, str_ws_10.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    data = lxb_css_value_by_id((*display).b as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*display).c
        == LXB_CSS_PROPERTY__UNDEF as ::core::ffi::c_int as lxb_css_display_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb
        .expect("non-null function pointer")(str_ws_10.data, str_ws_10.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    data = lxb_css_value_by_id((*display).c as uintptr_t);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return LXB_STATUS_ERROR_NOT_EXISTS as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")((*data).name, (*data).length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_order_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_order_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_order_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_order_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_integer_type_sr(
        style as *const lxb_css_value_integer_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_visibility_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_visibility_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_visibility_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_visibility_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut vb: *const lxb_css_property_visibility_t = style
        as *const lxb_css_property_visibility_t;
    return lxb_css_value_serialize((*vb).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_width_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_width_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_width_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_width_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut width: *const lxb_css_property_width_t = property
        as *const lxb_css_property_width_t;
    match (*width).type_0 {
        20 | 264 => return lxb_css_value_length_sr(&raw const (*width).u.length, cb, ctx),
        21 => {
            return lxb_css_value_percentage_sr(&raw const (*width).u.percentage, cb, ctx);
        }
        0 => {}
        _ => return lxb_css_value_serialize((*width).type_0, cb, ctx),
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_height_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_height_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_height_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_height_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_box_sizing_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_box_sizing_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_box_sizing_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_box_sizing_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut bsize: *const lxb_css_property_box_sizing_t = property
        as *const lxb_css_property_box_sizing_t;
    return lxb_css_value_serialize((*bsize).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_width_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_min_width_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_width_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_width_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_height_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_min_height_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_height_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_min_height_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_width_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_max_width_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_width_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_width_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_height_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_max_height_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_height_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_max_height_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_margin_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut margin: *const lxb_css_property_margin_t = property
        as *const lxb_css_property_margin_t;
    status = lxb_css_value_length_percentage_sr(&raw const (*margin).top, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*margin).right.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")(str_ws_5.data, str_ws_5.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_length_percentage_sr(&raw const (*margin).right, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*margin).bottom.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")(str_ws_5.data, str_ws_5.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_length_percentage_sr(&raw const (*margin).bottom, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*margin).left.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")(str_ws_5.data, str_ws_5.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lxb_css_value_length_percentage_sr(&raw const (*margin).left, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_top_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_margin_top_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_top_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_top_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_right_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_margin_right_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_right_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_right_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_bottom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_margin_bottom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_bottom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_bottom_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_left_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_margin_left_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_left_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_margin_left_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_padding_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_margin_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_top_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_padding_top_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_top_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_top_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_right_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_padding_right_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_right_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_right_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_bottom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_padding_bottom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_bottom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_bottom_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_left_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_padding_left_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_left_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_padding_left_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        property as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ws_print: bool = false;
    let mut status: lxb_status_t = 0;
    let mut border: *const lxb_css_property_border_t = property
        as *const lxb_css_property_border_t;
    ws_print = false_0 != 0;
    if (*border).width.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        status = lxb_css_value_length_type_sr(&raw const (*border).width, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*border).style
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_11.data, str_ws_11.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize((*border).style, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*border).color.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_11.data, str_ws_11.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_value_color_serialize(&raw const (*border).color, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_top_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_border_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_right_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_border_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_bottom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_border_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_left_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_border_serialize(property, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_top_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_top_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(style as *const lxb_css_value_color_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_right_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_right_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(style as *const lxb_css_value_color_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_bottom_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_bottom_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(style as *const lxb_css_value_color_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_border_left_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_border_left_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(style as *const lxb_css_value_color_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_background_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_background_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_background_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_background_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(style as *const lxb_css_value_color_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut property: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, property, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_color_serialize(
    mut property: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_color_serialize(
        property as *const lxb_css_value_color_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_opacity_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_opacity_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_opacity_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_opacity_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_percentage_sr(
        style as *const lxb_css_value_number_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_position_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_position_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_position_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_position_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut position: *const lxb_css_property_position_t = style
        as *const lxb_css_property_position_t;
    return lxb_css_value_serialize((*position).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_top_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_top_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_top_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_top_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        style as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_right_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_right_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_right_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_right_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_bottom_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_bottom_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_bottom_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_bottom_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_left_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_left_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_left_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_left_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_start_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_inset_block_start_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_start_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_start_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_start_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_inset_inline_start_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_start_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_start_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_end_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_inset_block_end_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_end_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_block_end_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_end_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_inset_inline_end_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_end_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_inset_inline_end_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_top_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_transform_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_transform_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_transform_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_transform_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ws_print: bool = false;
    let mut status: lxb_status_t = 0;
    let mut tt: *const lxb_css_property_text_transform_t = style
        as *const lxb_css_property_text_transform_t;
    ws_print = false_0 != 0;
    if (*tt).type_case
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_transform_type_t
    {
        status = lxb_css_value_serialize(
            (*tt).type_case as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*tt).full_width
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_transform_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_0.data, str_ws_0.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize(
            (*tt).full_width as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*tt).full_size_kana
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_transform_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_0.data, str_ws_0.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_value_serialize(
            (*tt).full_size_kana as lxb_css_value_type_t,
            cb,
            ctx,
        );
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_align_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ta: *const lxb_css_property_text_align_t = style
        as *const lxb_css_property_text_align_t;
    return lxb_css_value_serialize((*ta).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_all_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_align_all_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_all_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_all_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut taa: *const lxb_css_property_text_align_all_t = style
        as *const lxb_css_property_text_align_all_t;
    return lxb_css_value_serialize((*taa).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_last_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_align_last_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_last_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_align_last_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut tal: *const lxb_css_property_text_align_last_t = style
        as *const lxb_css_property_text_align_last_t;
    return lxb_css_value_serialize((*tal).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_justify_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_justify_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_justify_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_justify_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut tj: *const lxb_css_property_text_justify_t = style
        as *const lxb_css_property_text_justify_t;
    return lxb_css_value_serialize((*tj).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_indent_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_indent_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_indent_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_indent_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut ti: *const lxb_css_property_text_indent_t = style
        as *const lxb_css_property_text_indent_t;
    if (*ti).type_0
        == LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int as lxb_css_text_indent_type_t
    {
        status = lxb_css_value_length_percentage_sr(&raw const (*ti).length, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    } else if (*ti).type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_indent_type_t
    {
        status = lxb_css_value_serialize((*ti).type_0 as lxb_css_value_type_t, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if (*ti).hanging
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_indent_type_t
    {
        status = cb
            .expect("non-null function pointer")(str_ws_1.data, str_ws_1.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_value_serialize((*ti).hanging as lxb_css_value_type_t, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if (*ti).each_line
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_text_indent_type_t
    {
        status = cb
            .expect("non-null function pointer")(str_ws_1.data, str_ws_1.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        return lxb_css_value_serialize((*ti).each_line as lxb_css_value_type_t, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_white_space_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_white_space_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_white_space_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_white_space_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ws: *const lxb_css_property_white_space_t = style
        as *const lxb_css_property_white_space_t;
    return lxb_css_value_serialize((*ws).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_tab_size_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_tab_size_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_tab_size_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_tab_size_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_length_sr(
        style as *const lxb_css_value_number_length_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_break_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_word_break_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_break_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_break_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut wb: *const lxb_css_property_word_break_t = style
        as *const lxb_css_property_word_break_t;
    return lxb_css_value_serialize((*wb).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_break_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_line_break_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_break_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_break_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut lb: *const lxb_css_property_line_break_t = style
        as *const lxb_css_property_line_break_t;
    return lxb_css_value_serialize((*lb).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hyphens_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_hyphens_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hyphens_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hyphens_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut hpns: *const lxb_css_property_hyphens_t = style
        as *const lxb_css_property_hyphens_t;
    return lxb_css_value_serialize((*hpns).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_wrap_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_overflow_wrap_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_wrap_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_wrap_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ow: *const lxb_css_property_overflow_wrap_t = style
        as *const lxb_css_property_overflow_wrap_t;
    return lxb_css_value_serialize((*ow).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_wrap_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_word_wrap_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_wrap_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_wrap_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ww: *const lxb_css_property_word_wrap_t = style
        as *const lxb_css_property_word_wrap_t;
    return lxb_css_value_serialize((*ww).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_spacing_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_word_spacing_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_spacing_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_word_spacing_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_type_sr(
        style as *const lxb_css_value_length_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_letter_spacing_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_letter_spacing_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_letter_spacing_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_letter_spacing_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_type_sr(
        style as *const lxb_css_value_length_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hanging_punctuation_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_hanging_punctuation_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hanging_punctuation_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_hanging_punctuation_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ws_print: bool = false;
    let mut status: lxb_status_t = 0;
    let mut hp: *const lxb_css_property_hanging_punctuation_t = style
        as *const lxb_css_property_hanging_punctuation_t;
    ws_print = false_0 != 0;
    if (*hp).type_first
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_hanging_punctuation_type_t
    {
        status = lxb_css_value_serialize(
            (*hp).type_first as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*hp).force_allow
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_hanging_punctuation_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_6.data, str_ws_6.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize(
            (*hp).force_allow as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        ws_print = true_0 != 0;
    }
    if (*hp).last
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_hanging_punctuation_type_t
    {
        if ws_print {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_6.data, str_ws_6.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_value_serialize((*hp).last as lxb_css_value_type_t, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_family_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_font_family_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_family_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    let mut ff: *mut lxb_css_property_font_family_t = style
        as *mut lxb_css_property_font_family_t;
    let mut name: *mut lxb_css_property_family_name_t = ::core::ptr::null_mut::<
        lxb_css_property_family_name_t,
    >();
    let mut next: *mut lxb_css_property_family_name_t = ::core::ptr::null_mut::<
        lxb_css_property_family_name_t,
    >();
    name = (*ff).first;
    while php_zend_type_core::ptr_is_present(name.is_null()) {
        next = (*name).next;
        if !(*name).generic {
            lexbor_str_destroy(&raw mut (*name).u.str_0, (*memory).mraw, false_0 != 0);
        }
        lexbor_mraw_free((*memory).mraw, name as *mut ::core::ffi::c_void);
        name = next;
    }
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_family_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut ff: *const lxb_css_property_font_family_t = style
        as *const lxb_css_property_font_family_t;
    let mut name: *const lxb_css_property_family_name_t = ::core::ptr::null::<
        lxb_css_property_family_name_t,
    >();
    name = (*ff).first;
    while php_zend_type_core::ptr_is_present(name.is_null()) {
        if (*name).generic {
            status = lxb_css_value_serialize(
                (*name).u.type_0 as lxb_css_value_type_t,
                cb,
                ctx,
            );
        } else {
            status = lxb_css_syntax_ident_or_string_serialize(
                (*name).u.str_0.data,
                (*name).u.str_0.length,
                cb,
                ctx,
            );
        }
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        name = (*name).next;
        if php_zend_type_core::ptr_is_present(name.is_null()) {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_comma.data, str_comma.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_weight_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_font_weight_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_weight_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_weight_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_type_sr(
        style as *const lxb_css_value_number_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_stretch_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_font_stretch_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_stretch_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_stretch_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_percentage_type_sr(
        style as *const lxb_css_value_percentage_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_style_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_font_style_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_style_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_style_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut fs: *const lxb_css_property_font_style_t = style
        as *const lxb_css_property_font_style_t;
    status = lxb_css_value_serialize((*fs).type_0, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*fs).angle.unit as ::core::ffi::c_uint
        != LXB_CSS_UNIT__UNDEF as ::core::ffi::c_int as lxb_css_unit_angle_t
            as ::core::ffi::c_uint
    {
        status = cb
            .expect("non-null function pointer")(str_ws_7.data, str_ws_7.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        status = lxb_css_value_angle_sr(&raw const (*fs).angle, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_size_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_font_size_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_size_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_font_size_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_type_sr(
        style as *const lxb_css_value_length_percentage_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_reference_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_float_reference_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_reference_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_reference_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut fr: *const lxb_css_property_float_reference_t = style
        as *const lxb_css_property_float_reference_t;
    return lxb_css_value_serialize((*fr).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_float_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut flt: *const lxb_css_property_float_t = style
        as *const lxb_css_property_float_t;
    status = lxb_css_value_serialize((*flt).type_0 as lxb_css_value_type_t, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*flt).length.type_0
        != LXB_CSS_VALUE__LENGTH as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    status = cb.expect("non-null function pointer")(str_o.data, str_o.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_length_sr(&raw const (*flt).length.length, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if (*flt).snap_type
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_float_type_t
    {
        return cb.expect("non-null function pointer")(str_c.data, str_c.length, ctx);
    }
    status = cb.expect("non-null function pointer")(str_cm.data, str_cm.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = lxb_css_value_serialize((*flt).snap_type as lxb_css_value_type_t, cb, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return cb.expect("non-null function pointer")(str_c.data, str_c.length, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_clear_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_clear_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_clear_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_clear_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut cls: *const lxb_css_property_clear_t = style
        as *const lxb_css_property_clear_t;
    return lxb_css_value_serialize((*cls).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_defer_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_float_defer_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_defer_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_defer_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut def: *const lxb_css_property_float_defer_t = style
        as *const lxb_css_property_float_defer_t;
    if (*def).type_0
        == LXB_CSS_FLOAT_DEFER__INTEGER as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return lxb_css_value_integer_sr(&raw const (*def).integer, cb, ctx);
    }
    return lxb_css_value_serialize((*def).type_0, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_offset_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_float_offset_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_offset_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_float_offset_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        style as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_flow_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_wrap_flow_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_flow_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_flow_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut wf: *const lxb_css_property_wrap_flow_t = style
        as *const lxb_css_property_wrap_flow_t;
    return lxb_css_value_serialize((*wf).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_through_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_wrap_through_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_through_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_wrap_through_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut wt: *const lxb_css_property_wrap_through_t = style
        as *const lxb_css_property_wrap_through_t;
    return lxb_css_value_serialize((*wt).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_direction_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_direction_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_direction_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_direction_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut fd: *const lxb_css_property_flex_direction_t = style
        as *const lxb_css_property_flex_direction_t;
    return lxb_css_value_serialize((*fd).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_wrap_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_wrap_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_wrap_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_wrap_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut fw: *const lxb_css_property_flex_wrap_t = style
        as *const lxb_css_property_flex_wrap_t;
    return lxb_css_value_serialize((*fw).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_flow_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_flow_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_flow_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_flow_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut ff: *const lxb_css_property_flex_flow_t = style
        as *const lxb_css_property_flex_flow_t;
    if (*ff).type_direction
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_flex_direction_type_t
    {
        status = lxb_css_value_serialize(
            (*ff).type_direction as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    if (*ff).wrap
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_flex_wrap_type_t
    {
        if (*ff).type_direction
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_flex_direction_type_t
        {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_8.data, str_ws_8.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_value_serialize((*ff).wrap as lxb_css_value_type_t, cb, ctx);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut flex: *const lxb_css_property_flex_t = style
        as *const lxb_css_property_flex_t;
    if (*flex).type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_flex_type_t
    {
        return lxb_css_value_serialize((*flex).type_0 as lxb_css_value_type_t, cb, ctx);
    }
    if (*flex).grow.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        status = lxb_css_value_number_sr(&raw const (*flex).grow.number, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if (*flex).shrink.type_0
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
        {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_9.data, str_ws_9.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            status = lxb_css_value_number_sr(&raw const (*flex).shrink.number, cb, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
    }
    if (*flex).basis.type_0
        == LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    if (*flex).grow.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        status = cb
            .expect("non-null function pointer")(str_ws_9.data, str_ws_9.length, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return lxb_css_property_flex_basis_serialize(
        &raw const (*flex).basis as *const ::core::ffi::c_void,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_grow_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_grow_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_grow_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_grow_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_type_sr(
        style as *const lxb_css_value_number_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_shrink_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_shrink_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_shrink_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_shrink_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_type_sr(
        style as *const lxb_css_value_number_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_basis_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_flex_basis_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_basis_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_flex_basis_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_width_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_justify_content_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_justify_content_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_justify_content_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_justify_content_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut jc: *const lxb_css_property_justify_content_t = style
        as *const lxb_css_property_justify_content_t;
    return lxb_css_value_serialize((*jc).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_items_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_align_items_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_items_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_items_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ai: *const lxb_css_property_align_items_t = style
        as *const lxb_css_property_align_items_t;
    return lxb_css_value_serialize((*ai).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_self_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_align_self_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_self_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_self_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut as_0: *const lxb_css_property_align_self_t = style
        as *const lxb_css_property_align_self_t;
    return lxb_css_value_serialize((*as_0).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_content_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_align_content_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_content_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_align_content_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ac: *const lxb_css_property_align_content_t = style
        as *const lxb_css_property_align_content_t;
    return lxb_css_value_serialize((*ac).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_dominant_baseline_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_dominant_baseline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_dominant_baseline_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_dominant_baseline_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut db: *const lxb_css_property_dominant_baseline_t = style
        as *const lxb_css_property_dominant_baseline_t;
    return lxb_css_value_serialize((*db).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_vertical_align_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_vertical_align_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_vertical_align_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_vertical_align_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut is: bool = false;
    let mut status: lxb_status_t = 0;
    let mut va: *const lxb_css_property_vertical_align_t = style
        as *const lxb_css_property_vertical_align_t;
    is = false_0 != 0;
    if (*va).type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_vertical_align_type_t
    {
        status = lxb_css_value_serialize((*va).type_0 as lxb_css_value_type_t, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        is = true_0 != 0;
    }
    if (*va).alignment.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_alignment_baseline_type_t
    {
        if is {
            status = cb
                .expect("non-null function pointer")(str_ws.data, str_ws.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize(
            (*va).alignment.type_0 as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        is = true_0 != 0;
    }
    if (*va).shift.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        if is {
            status = cb
                .expect("non-null function pointer")(str_ws.data, str_ws.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_length_percentage_sr(&raw const (*va).shift, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_source_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_baseline_source_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_source_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_source_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut bs: *const lxb_css_property_baseline_source_t = style
        as *const lxb_css_property_baseline_source_t;
    return lxb_css_value_serialize((*bs).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_alignment_baseline_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_alignment_baseline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_alignment_baseline_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_alignment_baseline_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ab: *const lxb_css_property_alignment_baseline_t = style
        as *const lxb_css_property_alignment_baseline_t;
    return lxb_css_value_serialize((*ab).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_shift_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_baseline_shift_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_shift_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_baseline_shift_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_length_percentage_sr(
        style as *const lxb_css_value_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_height_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_line_height_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_height_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_line_height_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_number_length_percentage_type_sr(
        style as *const lxb_css_value_number_length_percentage_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_z_index_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_z_index_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_z_index_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_z_index_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_value_integer_type_sr(
        style as *const lxb_css_value_integer_type_t,
        cb,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_direction_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_direction_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_direction_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_direction_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut dr: *const lxb_css_property_direction_t = style
        as *const lxb_css_property_direction_t;
    return lxb_css_value_serialize((*dr).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_unicode_bidi_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_unicode_bidi_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_unicode_bidi_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_unicode_bidi_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ub: *const lxb_css_property_unicode_bidi_t = style
        as *const lxb_css_property_unicode_bidi_t;
    return lxb_css_value_serialize((*ub).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_writing_mode_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_writing_mode_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_writing_mode_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_writing_mode_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut wm: *const lxb_css_property_writing_mode_t = style
        as *const lxb_css_property_writing_mode_t;
    return lxb_css_value_serialize((*wm).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_orientation_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_orientation_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_orientation_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_orientation_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut to: *const lxb_css_property_text_orientation_t = style
        as *const lxb_css_property_text_orientation_t;
    return lxb_css_value_serialize((*to).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_combine_upright_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_combine_upright_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_combine_upright_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_combine_upright_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut tcu: *const lxb_css_property_text_combine_upright_t = style
        as *const lxb_css_property_text_combine_upright_t;
    if (*tcu).type_0
        == LXB_CSS_TEXT_COMBINE_UPRIGHT_DIGITS as ::core::ffi::c_int
            as lxb_css_text_combine_upright_type_t
    {
        status = lxb_css_value_serialize((*tcu).type_0 as lxb_css_value_type_t, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        if (*tcu).digits.num != 0 as ::core::ffi::c_long {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_4.data, str_ws_4.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
            return lxb_css_value_integer_sr(&raw const (*tcu).digits, cb, ctx);
        }
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_css_value_serialize((*tcu).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_x_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_overflow_x_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_x_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_x_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ox: *const lxb_css_property_overflow_x_t = style
        as *const lxb_css_property_overflow_x_t;
    return lxb_css_value_serialize((*ox).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_y_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_overflow_y_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_y_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_y_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut oy: *const lxb_css_property_overflow_y_t = style
        as *const lxb_css_property_overflow_y_t;
    return lxb_css_value_serialize((*oy).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_block_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_overflow_block_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_block_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_block_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut ob: *const lxb_css_property_overflow_block_t = style
        as *const lxb_css_property_overflow_block_t;
    return lxb_css_value_serialize((*ob).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_inline_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_overflow_inline_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_inline_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_overflow_inline_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut oi: *const lxb_css_property_overflow_inline_t = style
        as *const lxb_css_property_overflow_inline_t;
    return lxb_css_value_serialize((*oi).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_overflow_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_overflow_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_overflow_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_overflow_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut to: *const lxb_css_property_text_overflow_t = style
        as *const lxb_css_property_text_overflow_t;
    return lxb_css_value_serialize((*to).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_line_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_decoration_line_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_line_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_line_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut itis: bool = false;
    let mut status: lxb_status_t = 0;
    let mut tdl: *const lxb_css_property_text_decoration_line_t = style
        as *const lxb_css_property_text_decoration_line_t;
    itis = false_0 != 0;
    if (*tdl).underline
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_line_type_t
    {
        status = lxb_css_value_serialize(
            (*tdl).underline as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        itis = true_0 != 0;
    }
    if (*tdl).overline
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_line_type_t
    {
        if itis {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_2.data, str_ws_2.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize(
            (*tdl).overline as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        itis = true_0 != 0;
    }
    if (*tdl).line_through
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_line_type_t
    {
        if itis {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_2.data, str_ws_2.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_value_serialize(
            (*tdl).line_through as lxb_css_value_type_t,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        itis = true_0 != 0;
    }
    if (*tdl).blink
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_line_type_t
    {
        if itis {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_2.data, str_ws_2.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_value_serialize((*tdl).blink as lxb_css_value_type_t, cb, ctx);
    }
    if itis {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    return lxb_css_value_serialize((*tdl).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_style_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_decoration_style_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_style_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_style_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut tds: *const lxb_css_property_text_decoration_style_t = style
        as *const lxb_css_property_text_decoration_style_t;
    return lxb_css_value_serialize((*tds).type_0 as lxb_css_value_type_t, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_color_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_decoration_color_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_color_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_color_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    return lxb_css_property_color_serialize(style, cb, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_create(
    mut memory: *mut lxb_css_memory_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_calloc(
        (*memory).mraw,
        ::core::mem::size_of::<lxb_css_property_text_decoration_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_destroy(
    mut memory: *mut lxb_css_memory_t,
    mut style: *mut ::core::ffi::c_void,
    mut self_destroy: bool,
) -> *mut ::core::ffi::c_void {
    return lxb_css_property__undef_destroy(memory, style, self_destroy);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_property_text_decoration_serialize(
    mut style: *const ::core::ffi::c_void,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut itis: bool = false;
    let mut status: lxb_status_t = 0;
    let mut td: *const lxb_css_property_text_decoration_t = style
        as *const lxb_css_property_text_decoration_t;
    itis = false_0 != 0;
    if (*td).line.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_line_type_t
        || (*td).line.underline
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_text_decoration_line_type_t
        || (*td).line.overline
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_text_decoration_line_type_t
        || (*td).line.line_through
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_text_decoration_line_type_t
        || (*td).line.blink
            != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
                as lxb_css_text_decoration_line_type_t
    {
        status = lxb_css_property_text_decoration_line_serialize(
            &raw const (*td).line as *const ::core::ffi::c_void,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        itis = true_0 != 0;
    }
    if (*td).style.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int
            as lxb_css_text_decoration_style_type_t
    {
        if itis {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_3.data, str_ws_3.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_property_text_decoration_style_serialize(
            &raw const (*td).style as *const ::core::ffi::c_void,
            cb,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        itis = true_0 != 0;
    }
    if (*td).color.type_0
        != LXB_CSS_VALUE__UNDEF as ::core::ffi::c_int as lxb_css_value_type_t
    {
        if itis {
            status = cb
                .expect(
                    "non-null function pointer",
                )(str_ws_3.data, str_ws_3.length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        return lxb_css_property_text_decoration_color_serialize(
            &raw const (*td).color as *const ::core::ffi::c_void,
            cb,
            ctx,
        );
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn run_static_initializers() {
    lxb_css_property_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 186 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wrap-through\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WRAP_THROUGH as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WIDTH as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_COLOR as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-overflow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_OVERFLOW as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-combine-upright\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_TEXT_COMBINE_UPRIGHT as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 20 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"direction\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_DIRECTION as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"baseline-source\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BASELINE_SOURCE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"min-width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MIN_WIDTH as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"wrap-flow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WRAP_FLOW as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 1 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"align-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_ALIGN_CONTENT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"padding-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_PADDING_LEFT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_RIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-stretch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FONT_STRETCH as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-grow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_GROW as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-top-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER_TOP_COLOR as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-left-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_BORDER_LEFT_COLOR as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overflow-x\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OVERFLOW_X as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"clear\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_CLEAR as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 3 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"padding-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_PADDING_TOP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"word-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WORD_WRAP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER_TOP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FONT_STYLE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-transform\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_TRANSFORM as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"white-space\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WHITE_SPACE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"padding-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_PADDING_BOTTOM as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vertical-align\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_VERTICAL_ALIGN as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"visibility\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_VISIBILITY as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"min-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MIN_HEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inset-inline-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_INSET_INLINE_START as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-shrink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_SHRINK as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 7 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overflow-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OVERFLOW_WRAP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"letter-spacing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_LETTER_SPACING as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BOTTOM as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"max-width\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MAX_WIDTH as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 8 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dominant-baseline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_DOMINANT_BASELINE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"margin-top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MARGIN_TOP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 11 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"padding-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_PADDING_RIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER_BOTTOM as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-align-all\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_ALIGN_ALL as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-family\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FONT_FAMILY as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"alignment-baseline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_ALIGNMENT_BASELINE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"opacity\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OPACITY as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overflow-y\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OVERFLOW_Y as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-decoration-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_TEXT_DECORATION_COLOR as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 21 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_LEFT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hyphens\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_HYPHENS as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 13 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-flow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_FLOW as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 14 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"line-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_LINE_HEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"box-sizing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BOX_SIZING as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"background-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BACKGROUND_COLOR as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 15 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"display\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_DISPLAY as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 16 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-right-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_BORDER_RIGHT_COLOR as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-bottom-color\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_BORDER_BOTTOM_COLOR as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"margin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MARGIN as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"word-break\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WORD_BREAK as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 19 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"padding\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_PADDING as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"align-items\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_ALIGN_ITEMS as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"justify-content\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_JUSTIFY_CONTENT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_HEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inset-block-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_INSET_BLOCK_END as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inset-inline-end\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_INSET_INLINE_END as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overflow-inline\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OVERFLOW_INLINE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-size\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FONT_SIZE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"position\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_POSITION as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 22 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLOAT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"top\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TOP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"float-reference\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLOAT_REFERENCE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"font-weight\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FONT_WEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"float-offset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLOAT_OFFSET as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 23 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"margin-bottom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MARGIN_BOTTOM as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"order\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_ORDER as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"z-index\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_Z_INDEX as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-basis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_BASIS as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 24 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"writing-mode\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WRITING_MODE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER_LEFT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"border-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BORDER_RIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hanging-punctuation\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_HANGING_PUNCTUATION as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"baseline-shift\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_BASELINE_SHIFT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-justify\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_JUSTIFY as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 26 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"float-defer\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLOAT_DEFER as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"max-height\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MAX_HEIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 28 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"margin-left\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MARGIN_LEFT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"margin-right\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_MARGIN_RIGHT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"unicode-bidi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_UNICODE_BIDI as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tab-size\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TAB_SIZE as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-wrap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_WRAP as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"align-self\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_ALIGN_SELF as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-decoration-line\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_TEXT_DECORATION_LINE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 20 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-decoration-style\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_TEXT_DECORATION_STYLE as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 21 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"inset-block-start\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(
                    LXB_CSS_PROPERTY_INSET_BLOCK_START as ::core::ffi::c_int as isize,
                ) as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-align\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_ALIGN as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 29 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"word-spacing\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_WORD_SPACING as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-decoration\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_DECORATION as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-orientation\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_ORIENTATION as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"overflow-block\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_OVERFLOW_BLOCK as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-indent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_INDENT as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"flex-direction\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_FLEX_DIRECTION as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"line-break\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_LINE_BREAK as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"text-align-last\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_property_data as *const lxb_css_entry_data_t)
                .offset(LXB_CSS_PROPERTY_TEXT_ALIGN_LAST as ::core::ffi::c_int as isize)
                as *const lxb_css_entry_data_t as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
    ];
    str_ws = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_0 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_1 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_2 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_3 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_4 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_5 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_6 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_7 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_comma = lexbor_str_t {
        data: b", \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_o = lexbor_str_t {
        data: b"(\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_cm = lexbor_str_t {
        data: b", \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_c = lexbor_str_t {
        data: b")\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_8 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_9 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_10 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    str_ws_11 = lexbor_str_t {
        data: b" \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
