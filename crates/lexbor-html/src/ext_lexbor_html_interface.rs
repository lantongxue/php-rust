#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
pub type lxb_html_tree = php_lexbor_layout::LxbHtmlTreeOpaque;
pub type lxb_dom_document_css = php_lexbor_layout::LxbDomDocumentCssOpaque;
unsafe extern "C" {
    safe fn lxb_dom_text_interface_destroy(text: *mut lxb_dom_text_t) -> *mut lxb_dom_text_t;
    safe fn lxb_dom_text_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_text_t;
    safe fn lxb_dom_text_interface_clone(
        document: *mut lxb_dom_document_t,
        text: *const lxb_dom_text_t,
    ) -> *mut lxb_dom_text_t;
    safe fn lxb_dom_processing_instruction_interface_destroy(
        processing_instruction: *mut lxb_dom_processing_instruction_t,
    ) -> *mut lxb_dom_processing_instruction_t;
    safe fn lxb_dom_processing_instruction_interface_clone(
        document: *mut lxb_dom_document_t,
        processing_instruction: *const lxb_dom_processing_instruction_t,
    ) -> *mut lxb_dom_processing_instruction_t;
    safe fn lxb_dom_node_interface_clone(
        document: *mut lxb_dom_document_t,
        node: *const lxb_dom_node_t,
        is_attr: bool,
    ) -> *mut lxb_dom_node_t;
    safe fn lxb_dom_element_interface_destroy(
        element: *mut lxb_dom_element_t,
    ) -> *mut lxb_dom_element_t;
    safe fn lxb_dom_element_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_element_t;
    safe fn lxb_dom_element_interface_copy(
        dst: *mut lxb_dom_element_t,
        src: *const lxb_dom_element_t,
    ) -> lxb_status_t;
    safe fn lxb_dom_document_type_interface_destroy(
        document_type: *mut lxb_dom_document_type_t,
    ) -> *mut lxb_dom_document_type_t;
    safe fn lxb_dom_document_type_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_document_type_t;
    safe fn lxb_dom_document_type_interface_clone(
        document: *mut lxb_dom_document_t,
        dtype: *const lxb_dom_document_type_t,
    ) -> *mut lxb_dom_document_type_t;
    safe fn lxb_dom_document_interface_destroy(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    safe fn lxb_dom_document_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    safe fn lxb_dom_document_interface_clone(
        document: *mut lxb_dom_document_t,
        doc: *const lxb_dom_document_t,
    ) -> *mut lxb_dom_document_t;
    safe fn lxb_dom_document_fragment_interface_destroy(
        document_fragment: *mut lxb_dom_document_fragment_t,
    ) -> *mut lxb_dom_document_fragment_t;
    safe fn lxb_dom_comment_interface_destroy(
        comment: *mut lxb_dom_comment_t,
    ) -> *mut lxb_dom_comment_t;
    safe fn lxb_dom_comment_interface_create(
        document: *mut lxb_dom_document_t,
    ) -> *mut lxb_dom_comment_t;
    safe fn lxb_dom_comment_interface_clone(
        document: *mut lxb_dom_document_t,
        text: *const lxb_dom_comment_t,
    ) -> *mut lxb_dom_comment_t;
    safe fn lxb_dom_cdata_section_interface_destroy(
        cdata_section: *mut lxb_dom_cdata_section_t,
    ) -> *mut lxb_dom_cdata_section_t;
    safe fn lxb_dom_attr_interface_destroy(attr: *mut lxb_dom_attr_t) -> *mut lxb_dom_attr_t;
    safe fn lxb_html_video_element_interface_destroy(
        video_element: *mut lxb_html_video_element_t,
    ) -> *mut lxb_html_video_element_t;
    fn lxb_html_video_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_video_element_t;
    safe fn lxb_html_unknown_element_interface_destroy(
        unknown_element: *mut lxb_html_unknown_element_t,
    ) -> *mut lxb_html_unknown_element_t;
    fn lxb_html_unknown_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_unknown_element_t;
    safe fn lxb_html_u_list_element_interface_destroy(
        u_list_element: *mut lxb_html_u_list_element_t,
    ) -> *mut lxb_html_u_list_element_t;
    fn lxb_html_u_list_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_u_list_element_t;
    safe fn lxb_html_track_element_interface_destroy(
        track_element: *mut lxb_html_track_element_t,
    ) -> *mut lxb_html_track_element_t;
    fn lxb_html_track_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_track_element_t;
    safe fn lxb_html_title_element_interface_destroy(
        title_element: *mut lxb_html_title_element_t,
    ) -> *mut lxb_html_title_element_t;
    fn lxb_html_title_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_title_element_t;
    safe fn lxb_html_time_element_interface_destroy(
        time_element: *mut lxb_html_time_element_t,
    ) -> *mut lxb_html_time_element_t;
    fn lxb_html_time_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_time_element_t;
    safe fn lxb_html_text_area_element_interface_destroy(
        text_area_element: *mut lxb_html_text_area_element_t,
    ) -> *mut lxb_html_text_area_element_t;
    fn lxb_html_text_area_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_text_area_element_t;
    safe fn lxb_html_template_element_interface_destroy(
        template_element: *mut lxb_html_template_element_t,
    ) -> *mut lxb_html_template_element_t;
    fn lxb_html_template_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_template_element_t;
    safe fn lxb_html_table_section_element_interface_destroy(
        table_section_element: *mut lxb_html_table_section_element_t,
    ) -> *mut lxb_html_table_section_element_t;
    fn lxb_html_table_section_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_section_element_t;
    safe fn lxb_html_table_row_element_interface_destroy(
        table_row_element: *mut lxb_html_table_row_element_t,
    ) -> *mut lxb_html_table_row_element_t;
    fn lxb_html_table_row_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_row_element_t;
    safe fn lxb_html_table_element_interface_destroy(
        table_element: *mut lxb_html_table_element_t,
    ) -> *mut lxb_html_table_element_t;
    fn lxb_html_table_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_element_t;
    safe fn lxb_html_table_col_element_interface_destroy(
        table_col_element: *mut lxb_html_table_col_element_t,
    ) -> *mut lxb_html_table_col_element_t;
    fn lxb_html_table_col_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_col_element_t;
    safe fn lxb_html_table_cell_element_interface_destroy(
        table_cell_element: *mut lxb_html_table_cell_element_t,
    ) -> *mut lxb_html_table_cell_element_t;
    fn lxb_html_table_cell_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_cell_element_t;
    safe fn lxb_html_table_caption_element_interface_destroy(
        table_caption_element: *mut lxb_html_table_caption_element_t,
    ) -> *mut lxb_html_table_caption_element_t;
    fn lxb_html_table_caption_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_table_caption_element_t;
    safe fn lxb_html_style_element_interface_destroy(
        style_element: *mut lxb_html_style_element_t,
    ) -> *mut lxb_html_style_element_t;
    fn lxb_html_style_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_style_element_t;
    safe fn lxb_html_span_element_interface_destroy(
        span_element: *mut lxb_html_span_element_t,
    ) -> *mut lxb_html_span_element_t;
    fn lxb_html_span_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_span_element_t;
    safe fn lxb_html_source_element_interface_destroy(
        source_element: *mut lxb_html_source_element_t,
    ) -> *mut lxb_html_source_element_t;
    fn lxb_html_source_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_source_element_t;
    safe fn lxb_html_slot_element_interface_destroy(
        slot_element: *mut lxb_html_slot_element_t,
    ) -> *mut lxb_html_slot_element_t;
    fn lxb_html_slot_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_slot_element_t;
    safe fn lxb_html_selectedcontent_element_interface_destroy(
        selectedcontent_element: *mut lxb_html_selectedcontent_element_t,
    ) -> *mut lxb_html_selectedcontent_element_t;
    fn lxb_html_selectedcontent_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_selectedcontent_element_t;
    safe fn lxb_html_select_element_interface_destroy(
        select_element: *mut lxb_html_select_element_t,
    ) -> *mut lxb_html_select_element_t;
    fn lxb_html_select_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_select_element_t;
    safe fn lxb_html_search_element_interface_destroy(
        search_element: *mut lxb_html_search_element_t,
    ) -> *mut lxb_html_search_element_t;
    fn lxb_html_search_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_search_element_t;
    safe fn lxb_html_script_element_interface_destroy(
        script_element: *mut lxb_html_script_element_t,
    ) -> *mut lxb_html_script_element_t;
    fn lxb_html_script_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_script_element_t;
    safe fn lxb_html_quote_element_interface_destroy(
        quote_element: *mut lxb_html_quote_element_t,
    ) -> *mut lxb_html_quote_element_t;
    fn lxb_html_quote_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_quote_element_t;
    safe fn lxb_html_progress_element_interface_destroy(
        progress_element: *mut lxb_html_progress_element_t,
    ) -> *mut lxb_html_progress_element_t;
    fn lxb_html_progress_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_progress_element_t;
    safe fn lxb_html_pre_element_interface_destroy(
        pre_element: *mut lxb_html_pre_element_t,
    ) -> *mut lxb_html_pre_element_t;
    fn lxb_html_pre_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_pre_element_t;
    safe fn lxb_html_picture_element_interface_destroy(
        picture_element: *mut lxb_html_picture_element_t,
    ) -> *mut lxb_html_picture_element_t;
    fn lxb_html_picture_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_picture_element_t;
    safe fn lxb_html_param_element_interface_destroy(
        param_element: *mut lxb_html_param_element_t,
    ) -> *mut lxb_html_param_element_t;
    fn lxb_html_param_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_param_element_t;
    safe fn lxb_html_paragraph_element_interface_destroy(
        paragraph_element: *mut lxb_html_paragraph_element_t,
    ) -> *mut lxb_html_paragraph_element_t;
    fn lxb_html_paragraph_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_paragraph_element_t;
    safe fn lxb_html_output_element_interface_destroy(
        output_element: *mut lxb_html_output_element_t,
    ) -> *mut lxb_html_output_element_t;
    fn lxb_html_output_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_output_element_t;
    safe fn lxb_html_option_element_interface_destroy(
        option_element: *mut lxb_html_option_element_t,
    ) -> *mut lxb_html_option_element_t;
    fn lxb_html_option_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_option_element_t;
    safe fn lxb_html_opt_group_element_interface_destroy(
        opt_group_element: *mut lxb_html_opt_group_element_t,
    ) -> *mut lxb_html_opt_group_element_t;
    fn lxb_html_opt_group_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_opt_group_element_t;
    safe fn lxb_html_object_element_interface_destroy(
        object_element: *mut lxb_html_object_element_t,
    ) -> *mut lxb_html_object_element_t;
    fn lxb_html_object_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_object_element_t;
    safe fn lxb_html_o_list_element_interface_destroy(
        o_list_element: *mut lxb_html_o_list_element_t,
    ) -> *mut lxb_html_o_list_element_t;
    fn lxb_html_o_list_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_o_list_element_t;
    safe fn lxb_html_mod_element_interface_destroy(
        mod_element: *mut lxb_html_mod_element_t,
    ) -> *mut lxb_html_mod_element_t;
    fn lxb_html_mod_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_mod_element_t;
    safe fn lxb_html_meter_element_interface_destroy(
        meter_element: *mut lxb_html_meter_element_t,
    ) -> *mut lxb_html_meter_element_t;
    fn lxb_html_meter_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_meter_element_t;
    safe fn lxb_html_meta_element_interface_destroy(
        meta_element: *mut lxb_html_meta_element_t,
    ) -> *mut lxb_html_meta_element_t;
    fn lxb_html_meta_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_meta_element_t;
    safe fn lxb_html_menu_element_interface_destroy(
        menu_element: *mut lxb_html_menu_element_t,
    ) -> *mut lxb_html_menu_element_t;
    fn lxb_html_menu_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_menu_element_t;
    safe fn lxb_html_marquee_element_interface_destroy(
        marquee_element: *mut lxb_html_marquee_element_t,
    ) -> *mut lxb_html_marquee_element_t;
    fn lxb_html_marquee_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_marquee_element_t;
    safe fn lxb_html_map_element_interface_destroy(
        map_element: *mut lxb_html_map_element_t,
    ) -> *mut lxb_html_map_element_t;
    fn lxb_html_map_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_map_element_t;
    safe fn lxb_html_link_element_interface_destroy(
        link_element: *mut lxb_html_link_element_t,
    ) -> *mut lxb_html_link_element_t;
    fn lxb_html_link_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_link_element_t;
    safe fn lxb_html_li_element_interface_destroy(
        li_element: *mut lxb_html_li_element_t,
    ) -> *mut lxb_html_li_element_t;
    fn lxb_html_li_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_li_element_t;
    safe fn lxb_html_legend_element_interface_destroy(
        legend_element: *mut lxb_html_legend_element_t,
    ) -> *mut lxb_html_legend_element_t;
    fn lxb_html_legend_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_legend_element_t;
    safe fn lxb_html_label_element_interface_destroy(
        label_element: *mut lxb_html_label_element_t,
    ) -> *mut lxb_html_label_element_t;
    fn lxb_html_label_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_label_element_t;
    safe fn lxb_html_input_element_interface_destroy(
        input_element: *mut lxb_html_input_element_t,
    ) -> *mut lxb_html_input_element_t;
    fn lxb_html_input_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_input_element_t;
    safe fn lxb_html_image_element_interface_destroy(
        image_element: *mut lxb_html_image_element_t,
    ) -> *mut lxb_html_image_element_t;
    fn lxb_html_image_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_image_element_t;
    safe fn lxb_html_iframe_element_interface_destroy(
        iframe_element: *mut lxb_html_iframe_element_t,
    ) -> *mut lxb_html_iframe_element_t;
    fn lxb_html_iframe_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_iframe_element_t;
    safe fn lxb_html_html_element_interface_destroy(
        html_element: *mut lxb_html_html_element_t,
    ) -> *mut lxb_html_html_element_t;
    fn lxb_html_html_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_html_element_t;
    safe fn lxb_html_hr_element_interface_destroy(
        hr_element: *mut lxb_html_hr_element_t,
    ) -> *mut lxb_html_hr_element_t;
    fn lxb_html_hr_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_hr_element_t;
    safe fn lxb_html_heading_element_interface_destroy(
        heading_element: *mut lxb_html_heading_element_t,
    ) -> *mut lxb_html_heading_element_t;
    fn lxb_html_heading_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_heading_element_t;
    safe fn lxb_html_head_element_interface_destroy(
        head_element: *mut lxb_html_head_element_t,
    ) -> *mut lxb_html_head_element_t;
    fn lxb_html_head_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_head_element_t;
    safe fn lxb_html_frame_set_element_interface_destroy(
        frame_set_element: *mut lxb_html_frame_set_element_t,
    ) -> *mut lxb_html_frame_set_element_t;
    fn lxb_html_frame_set_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_frame_set_element_t;
    safe fn lxb_html_frame_element_interface_destroy(
        frame_element: *mut lxb_html_frame_element_t,
    ) -> *mut lxb_html_frame_element_t;
    fn lxb_html_frame_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_frame_element_t;
    safe fn lxb_html_form_element_interface_destroy(
        form_element: *mut lxb_html_form_element_t,
    ) -> *mut lxb_html_form_element_t;
    fn lxb_html_form_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_form_element_t;
    safe fn lxb_html_font_element_interface_destroy(
        font_element: *mut lxb_html_font_element_t,
    ) -> *mut lxb_html_font_element_t;
    fn lxb_html_font_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_font_element_t;
    safe fn lxb_html_field_set_element_interface_destroy(
        field_set_element: *mut lxb_html_field_set_element_t,
    ) -> *mut lxb_html_field_set_element_t;
    fn lxb_html_field_set_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_field_set_element_t;
    safe fn lxb_html_embed_element_interface_destroy(
        embed_element: *mut lxb_html_embed_element_t,
    ) -> *mut lxb_html_embed_element_t;
    fn lxb_html_embed_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_embed_element_t;
    safe fn lxb_html_element_interface_destroy(
        element: *mut lxb_html_element_t,
    ) -> *mut lxb_html_element_t;
    fn lxb_html_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_element_t;
    safe fn lxb_html_document_interface_destroy(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_document_t;
    safe fn lxb_html_document_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_document_t;
    safe fn lxb_html_div_element_interface_destroy(
        div_element: *mut lxb_html_div_element_t,
    ) -> *mut lxb_html_div_element_t;
    fn lxb_html_div_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_div_element_t;
    safe fn lxb_html_directory_element_interface_destroy(
        directory_element: *mut lxb_html_directory_element_t,
    ) -> *mut lxb_html_directory_element_t;
    fn lxb_html_directory_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_directory_element_t;
    safe fn lxb_html_dialog_element_interface_destroy(
        dialog_element: *mut lxb_html_dialog_element_t,
    ) -> *mut lxb_html_dialog_element_t;
    fn lxb_html_dialog_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_dialog_element_t;
    safe fn lxb_html_details_element_interface_destroy(
        details_element: *mut lxb_html_details_element_t,
    ) -> *mut lxb_html_details_element_t;
    fn lxb_html_details_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_details_element_t;
    safe fn lxb_html_data_list_element_interface_destroy(
        data_list_element: *mut lxb_html_data_list_element_t,
    ) -> *mut lxb_html_data_list_element_t;
    fn lxb_html_data_list_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_data_list_element_t;
    safe fn lxb_html_data_element_interface_destroy(
        data_element: *mut lxb_html_data_element_t,
    ) -> *mut lxb_html_data_element_t;
    fn lxb_html_data_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_data_element_t;
    safe fn lxb_html_d_list_element_interface_destroy(
        d_list_element: *mut lxb_html_d_list_element_t,
    ) -> *mut lxb_html_d_list_element_t;
    fn lxb_html_d_list_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_d_list_element_t;
    safe fn lxb_html_canvas_element_interface_destroy(
        canvas_element: *mut lxb_html_canvas_element_t,
    ) -> *mut lxb_html_canvas_element_t;
    fn lxb_html_canvas_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_canvas_element_t;
    safe fn lxb_html_button_element_interface_destroy(
        button_element: *mut lxb_html_button_element_t,
    ) -> *mut lxb_html_button_element_t;
    fn lxb_html_button_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_button_element_t;
    safe fn lxb_html_br_element_interface_destroy(
        br_element: *mut lxb_html_br_element_t,
    ) -> *mut lxb_html_br_element_t;
    fn lxb_html_br_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_br_element_t;
    safe fn lxb_html_body_element_interface_destroy(
        body_element: *mut lxb_html_body_element_t,
    ) -> *mut lxb_html_body_element_t;
    fn lxb_html_body_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_body_element_t;
    safe fn lxb_html_base_element_interface_destroy(
        base_element: *mut lxb_html_base_element_t,
    ) -> *mut lxb_html_base_element_t;
    fn lxb_html_base_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_base_element_t;
    safe fn lxb_html_audio_element_interface_destroy(
        audio_element: *mut lxb_html_audio_element_t,
    ) -> *mut lxb_html_audio_element_t;
    fn lxb_html_audio_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_audio_element_t;
    safe fn lxb_html_area_element_interface_destroy(
        area_element: *mut lxb_html_area_element_t,
    ) -> *mut lxb_html_area_element_t;
    fn lxb_html_area_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_area_element_t;
    safe fn lxb_html_anchor_element_interface_destroy(
        anchor_element: *mut lxb_html_anchor_element_t,
    ) -> *mut lxb_html_anchor_element_t;
    fn lxb_html_anchor_element_interface_create(
        document: *mut lxb_html_document_t,
    ) -> *mut lxb_html_anchor_element_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type uintptr_t = usize;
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
pub type lexbor_mem_chunk = php_lexbor_layout::LexborMemChunk;
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
pub type lexbor_mem = php_lexbor_layout::LexborMem;
pub type lexbor_mem_t = lexbor_mem;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_dobject_t = php_lexbor_layout::LexborDobject;
pub type lexbor_bst_entry = php_lexbor_layout::LexborBstEntry;
pub type lexbor_bst_entry_t = lexbor_bst_entry;
pub type lexbor_bst = php_lexbor_layout::LexborBst;
pub type lexbor_bst_t = lexbor_bst;
pub type lexbor_mraw_t = php_lexbor_layout::LexborMraw;
pub type lxb_html_tree_t = lxb_html_tree;
pub type lxb_tag_id_t = uintptr_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_TAG__LAST_ENTRY: C2RustUnnamed_0 = 198;
pub const LXB_TAG_XMP: C2RustUnnamed_0 = 197;
pub const LXB_TAG_WBR: C2RustUnnamed_0 = 196;
pub const LXB_TAG_VIDEO: C2RustUnnamed_0 = 195;
pub const LXB_TAG_VAR: C2RustUnnamed_0 = 194;
pub const LXB_TAG_UL: C2RustUnnamed_0 = 193;
pub const LXB_TAG_U: C2RustUnnamed_0 = 192;
pub const LXB_TAG_TT: C2RustUnnamed_0 = 191;
pub const LXB_TAG_TRACK: C2RustUnnamed_0 = 190;
pub const LXB_TAG_TR: C2RustUnnamed_0 = 189;
pub const LXB_TAG_TITLE: C2RustUnnamed_0 = 188;
pub const LXB_TAG_TIME: C2RustUnnamed_0 = 187;
pub const LXB_TAG_THEAD: C2RustUnnamed_0 = 186;
pub const LXB_TAG_TH: C2RustUnnamed_0 = 185;
pub const LXB_TAG_TFOOT: C2RustUnnamed_0 = 184;
pub const LXB_TAG_TEXTPATH: C2RustUnnamed_0 = 183;
pub const LXB_TAG_TEXTAREA: C2RustUnnamed_0 = 182;
pub const LXB_TAG_TEMPLATE: C2RustUnnamed_0 = 181;
pub const LXB_TAG_TD: C2RustUnnamed_0 = 180;
pub const LXB_TAG_TBODY: C2RustUnnamed_0 = 179;
pub const LXB_TAG_TABLE: C2RustUnnamed_0 = 178;
pub const LXB_TAG_SVG: C2RustUnnamed_0 = 177;
pub const LXB_TAG_SUP: C2RustUnnamed_0 = 176;
pub const LXB_TAG_SUMMARY: C2RustUnnamed_0 = 175;
pub const LXB_TAG_SUB: C2RustUnnamed_0 = 174;
pub const LXB_TAG_STYLE: C2RustUnnamed_0 = 173;
pub const LXB_TAG_STRONG: C2RustUnnamed_0 = 172;
pub const LXB_TAG_STRIKE: C2RustUnnamed_0 = 171;
pub const LXB_TAG_SPAN: C2RustUnnamed_0 = 170;
pub const LXB_TAG_SPACER: C2RustUnnamed_0 = 169;
pub const LXB_TAG_SOURCE: C2RustUnnamed_0 = 168;
pub const LXB_TAG_SMALL: C2RustUnnamed_0 = 167;
pub const LXB_TAG_SLOT: C2RustUnnamed_0 = 166;
pub const LXB_TAG_SELECTEDCONTENT: C2RustUnnamed_0 = 165;
pub const LXB_TAG_SELECT: C2RustUnnamed_0 = 164;
pub const LXB_TAG_SECTION: C2RustUnnamed_0 = 163;
pub const LXB_TAG_SEARCH: C2RustUnnamed_0 = 162;
pub const LXB_TAG_SCRIPT: C2RustUnnamed_0 = 161;
pub const LXB_TAG_SAMP: C2RustUnnamed_0 = 160;
pub const LXB_TAG_S: C2RustUnnamed_0 = 159;
pub const LXB_TAG_RUBY: C2RustUnnamed_0 = 158;
pub const LXB_TAG_RTC: C2RustUnnamed_0 = 157;
pub const LXB_TAG_RT: C2RustUnnamed_0 = 156;
pub const LXB_TAG_RP: C2RustUnnamed_0 = 155;
pub const LXB_TAG_RB: C2RustUnnamed_0 = 154;
pub const LXB_TAG_RADIALGRADIENT: C2RustUnnamed_0 = 153;
pub const LXB_TAG_Q: C2RustUnnamed_0 = 152;
pub const LXB_TAG_PROGRESS: C2RustUnnamed_0 = 151;
pub const LXB_TAG_PRE: C2RustUnnamed_0 = 150;
pub const LXB_TAG_PLAINTEXT: C2RustUnnamed_0 = 149;
pub const LXB_TAG_PICTURE: C2RustUnnamed_0 = 148;
pub const LXB_TAG_PATH: C2RustUnnamed_0 = 147;
pub const LXB_TAG_PARAM: C2RustUnnamed_0 = 146;
pub const LXB_TAG_P: C2RustUnnamed_0 = 145;
pub const LXB_TAG_OUTPUT: C2RustUnnamed_0 = 144;
pub const LXB_TAG_OPTION: C2RustUnnamed_0 = 143;
pub const LXB_TAG_OPTGROUP: C2RustUnnamed_0 = 142;
pub const LXB_TAG_OL: C2RustUnnamed_0 = 141;
pub const LXB_TAG_OBJECT: C2RustUnnamed_0 = 140;
pub const LXB_TAG_NOSCRIPT: C2RustUnnamed_0 = 139;
pub const LXB_TAG_NOFRAMES: C2RustUnnamed_0 = 138;
pub const LXB_TAG_NOEMBED: C2RustUnnamed_0 = 137;
pub const LXB_TAG_NOBR: C2RustUnnamed_0 = 136;
pub const LXB_TAG_NEXTID: C2RustUnnamed_0 = 135;
pub const LXB_TAG_NAV: C2RustUnnamed_0 = 134;
pub const LXB_TAG_MULTICOL: C2RustUnnamed_0 = 133;
pub const LXB_TAG_MTEXT: C2RustUnnamed_0 = 132;
pub const LXB_TAG_MS: C2RustUnnamed_0 = 131;
pub const LXB_TAG_MO: C2RustUnnamed_0 = 130;
pub const LXB_TAG_MN: C2RustUnnamed_0 = 129;
pub const LXB_TAG_MI: C2RustUnnamed_0 = 128;
pub const LXB_TAG_MGLYPH: C2RustUnnamed_0 = 127;
pub const LXB_TAG_MFENCED: C2RustUnnamed_0 = 126;
pub const LXB_TAG_METER: C2RustUnnamed_0 = 125;
pub const LXB_TAG_META: C2RustUnnamed_0 = 124;
pub const LXB_TAG_MENU: C2RustUnnamed_0 = 123;
pub const LXB_TAG_MATH: C2RustUnnamed_0 = 122;
pub const LXB_TAG_MARQUEE: C2RustUnnamed_0 = 121;
pub const LXB_TAG_MARK: C2RustUnnamed_0 = 120;
pub const LXB_TAG_MAP: C2RustUnnamed_0 = 119;
pub const LXB_TAG_MALIGNMARK: C2RustUnnamed_0 = 118;
pub const LXB_TAG_MAIN: C2RustUnnamed_0 = 117;
pub const LXB_TAG_LISTING: C2RustUnnamed_0 = 116;
pub const LXB_TAG_LINK: C2RustUnnamed_0 = 115;
pub const LXB_TAG_LINEARGRADIENT: C2RustUnnamed_0 = 114;
pub const LXB_TAG_LI: C2RustUnnamed_0 = 113;
pub const LXB_TAG_LEGEND: C2RustUnnamed_0 = 112;
pub const LXB_TAG_LABEL: C2RustUnnamed_0 = 111;
pub const LXB_TAG_KEYGEN: C2RustUnnamed_0 = 110;
pub const LXB_TAG_KBD: C2RustUnnamed_0 = 109;
pub const LXB_TAG_ISINDEX: C2RustUnnamed_0 = 108;
pub const LXB_TAG_INS: C2RustUnnamed_0 = 107;
pub const LXB_TAG_INPUT: C2RustUnnamed_0 = 106;
pub const LXB_TAG_IMG: C2RustUnnamed_0 = 105;
pub const LXB_TAG_IMAGE: C2RustUnnamed_0 = 104;
pub const LXB_TAG_IFRAME: C2RustUnnamed_0 = 103;
pub const LXB_TAG_I: C2RustUnnamed_0 = 102;
pub const LXB_TAG_HTML: C2RustUnnamed_0 = 101;
pub const LXB_TAG_HR: C2RustUnnamed_0 = 100;
pub const LXB_TAG_HGROUP: C2RustUnnamed_0 = 99;
pub const LXB_TAG_HEADER: C2RustUnnamed_0 = 98;
pub const LXB_TAG_HEAD: C2RustUnnamed_0 = 97;
pub const LXB_TAG_H6: C2RustUnnamed_0 = 96;
pub const LXB_TAG_H5: C2RustUnnamed_0 = 95;
pub const LXB_TAG_H4: C2RustUnnamed_0 = 94;
pub const LXB_TAG_H3: C2RustUnnamed_0 = 93;
pub const LXB_TAG_H2: C2RustUnnamed_0 = 92;
pub const LXB_TAG_H1: C2RustUnnamed_0 = 91;
pub const LXB_TAG_GLYPHREF: C2RustUnnamed_0 = 90;
pub const LXB_TAG_FRAMESET: C2RustUnnamed_0 = 89;
pub const LXB_TAG_FRAME: C2RustUnnamed_0 = 88;
pub const LXB_TAG_FORM: C2RustUnnamed_0 = 87;
pub const LXB_TAG_FOREIGNOBJECT: C2RustUnnamed_0 = 86;
pub const LXB_TAG_FOOTER: C2RustUnnamed_0 = 85;
pub const LXB_TAG_FONT: C2RustUnnamed_0 = 84;
pub const LXB_TAG_FIGURE: C2RustUnnamed_0 = 83;
pub const LXB_TAG_FIGCAPTION: C2RustUnnamed_0 = 82;
pub const LXB_TAG_FIELDSET: C2RustUnnamed_0 = 81;
pub const LXB_TAG_FETURBULENCE: C2RustUnnamed_0 = 80;
pub const LXB_TAG_FETILE: C2RustUnnamed_0 = 79;
pub const LXB_TAG_FESPOTLIGHT: C2RustUnnamed_0 = 78;
pub const LXB_TAG_FESPECULARLIGHTING: C2RustUnnamed_0 = 77;
pub const LXB_TAG_FEPOINTLIGHT: C2RustUnnamed_0 = 76;
pub const LXB_TAG_FEOFFSET: C2RustUnnamed_0 = 75;
pub const LXB_TAG_FEMORPHOLOGY: C2RustUnnamed_0 = 74;
pub const LXB_TAG_FEMERGENODE: C2RustUnnamed_0 = 73;
pub const LXB_TAG_FEMERGE: C2RustUnnamed_0 = 72;
pub const LXB_TAG_FEIMAGE: C2RustUnnamed_0 = 71;
pub const LXB_TAG_FEGAUSSIANBLUR: C2RustUnnamed_0 = 70;
pub const LXB_TAG_FEFUNCR: C2RustUnnamed_0 = 69;
pub const LXB_TAG_FEFUNCG: C2RustUnnamed_0 = 68;
pub const LXB_TAG_FEFUNCB: C2RustUnnamed_0 = 67;
pub const LXB_TAG_FEFUNCA: C2RustUnnamed_0 = 66;
pub const LXB_TAG_FEFLOOD: C2RustUnnamed_0 = 65;
pub const LXB_TAG_FEDROPSHADOW: C2RustUnnamed_0 = 64;
pub const LXB_TAG_FEDISTANTLIGHT: C2RustUnnamed_0 = 63;
pub const LXB_TAG_FEDISPLACEMENTMAP: C2RustUnnamed_0 = 62;
pub const LXB_TAG_FEDIFFUSELIGHTING: C2RustUnnamed_0 = 61;
pub const LXB_TAG_FECONVOLVEMATRIX: C2RustUnnamed_0 = 60;
pub const LXB_TAG_FECOMPOSITE: C2RustUnnamed_0 = 59;
pub const LXB_TAG_FECOMPONENTTRANSFER: C2RustUnnamed_0 = 58;
pub const LXB_TAG_FECOLORMATRIX: C2RustUnnamed_0 = 57;
pub const LXB_TAG_FEBLEND: C2RustUnnamed_0 = 56;
pub const LXB_TAG_EMBED: C2RustUnnamed_0 = 55;
pub const LXB_TAG_EM: C2RustUnnamed_0 = 54;
pub const LXB_TAG_DT: C2RustUnnamed_0 = 53;
pub const LXB_TAG_DL: C2RustUnnamed_0 = 52;
pub const LXB_TAG_DIV: C2RustUnnamed_0 = 51;
pub const LXB_TAG_DIR: C2RustUnnamed_0 = 50;
pub const LXB_TAG_DIALOG: C2RustUnnamed_0 = 49;
pub const LXB_TAG_DFN: C2RustUnnamed_0 = 48;
pub const LXB_TAG_DETAILS: C2RustUnnamed_0 = 47;
pub const LXB_TAG_DESC: C2RustUnnamed_0 = 46;
pub const LXB_TAG_DEL: C2RustUnnamed_0 = 45;
pub const LXB_TAG_DD: C2RustUnnamed_0 = 44;
pub const LXB_TAG_DATALIST: C2RustUnnamed_0 = 43;
pub const LXB_TAG_DATA: C2RustUnnamed_0 = 42;
pub const LXB_TAG_COLGROUP: C2RustUnnamed_0 = 41;
pub const LXB_TAG_COL: C2RustUnnamed_0 = 40;
pub const LXB_TAG_CODE: C2RustUnnamed_0 = 39;
pub const LXB_TAG_CLIPPATH: C2RustUnnamed_0 = 38;
pub const LXB_TAG_CITE: C2RustUnnamed_0 = 37;
pub const LXB_TAG_CENTER: C2RustUnnamed_0 = 36;
pub const LXB_TAG_CAPTION: C2RustUnnamed_0 = 35;
pub const LXB_TAG_CANVAS: C2RustUnnamed_0 = 34;
pub const LXB_TAG_BUTTON: C2RustUnnamed_0 = 33;
pub const LXB_TAG_BR: C2RustUnnamed_0 = 32;
pub const LXB_TAG_BODY: C2RustUnnamed_0 = 31;
pub const LXB_TAG_BLOCKQUOTE: C2RustUnnamed_0 = 30;
pub const LXB_TAG_BLINK: C2RustUnnamed_0 = 29;
pub const LXB_TAG_BIG: C2RustUnnamed_0 = 28;
pub const LXB_TAG_BGSOUND: C2RustUnnamed_0 = 27;
pub const LXB_TAG_BDO: C2RustUnnamed_0 = 26;
pub const LXB_TAG_BDI: C2RustUnnamed_0 = 25;
pub const LXB_TAG_BASEFONT: C2RustUnnamed_0 = 24;
pub const LXB_TAG_BASE: C2RustUnnamed_0 = 23;
pub const LXB_TAG_B: C2RustUnnamed_0 = 22;
pub const LXB_TAG_AUDIO: C2RustUnnamed_0 = 21;
pub const LXB_TAG_ASIDE: C2RustUnnamed_0 = 20;
pub const LXB_TAG_ARTICLE: C2RustUnnamed_0 = 19;
pub const LXB_TAG_AREA: C2RustUnnamed_0 = 18;
pub const LXB_TAG_APPLET: C2RustUnnamed_0 = 17;
pub const LXB_TAG_ANNOTATION_XML: C2RustUnnamed_0 = 16;
pub const LXB_TAG_ANIMATETRANSFORM: C2RustUnnamed_0 = 15;
pub const LXB_TAG_ANIMATEMOTION: C2RustUnnamed_0 = 14;
pub const LXB_TAG_ANIMATECOLOR: C2RustUnnamed_0 = 13;
pub const LXB_TAG_ALTGLYPHITEM: C2RustUnnamed_0 = 12;
pub const LXB_TAG_ALTGLYPHDEF: C2RustUnnamed_0 = 11;
pub const LXB_TAG_ALTGLYPH: C2RustUnnamed_0 = 10;
pub const LXB_TAG_ADDRESS: C2RustUnnamed_0 = 9;
pub const LXB_TAG_ACRONYM: C2RustUnnamed_0 = 8;
pub const LXB_TAG_ABBR: C2RustUnnamed_0 = 7;
pub const LXB_TAG_A: C2RustUnnamed_0 = 6;
pub const LXB_TAG__EM_DOCTYPE: C2RustUnnamed_0 = 5;
pub const LXB_TAG__EM_COMMENT: C2RustUnnamed_0 = 4;
pub const LXB_TAG__DOCUMENT: C2RustUnnamed_0 = 3;
pub const LXB_TAG__TEXT: C2RustUnnamed_0 = 2;
pub const LXB_TAG__END_OF_FILE: C2RustUnnamed_0 = 1;
pub const LXB_TAG__UNDEF: C2RustUnnamed_0 = 0;
pub type lxb_ns_id_t = uintptr_t;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_1 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_1 = 7;
pub const LXB_NS_XML: C2RustUnnamed_1 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_1 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_1 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_1 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_1 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_1 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_1 = 0;
pub type lxb_dom_event_target = php_lexbor_layout::LxbDomEventTarget;
pub type lxb_dom_event_target_t = lxb_dom_event_target;
pub type lxb_dom_node = php_lexbor_layout::LxbDomNode<lxb_dom_document_t>;
pub type lxb_dom_node_type_t = ::core::ffi::c_uint;
pub const LXB_DOM_NODE_TYPE_LAST_ENTRY: lxb_dom_node_type_t = 15;
pub const LXB_DOM_NODE_TYPE_SHADOW_ROOT: lxb_dom_node_type_t = 14;
pub const LXB_DOM_NODE_TYPE_CHARACTER_DATA: lxb_dom_node_type_t = 13;
pub const LXB_DOM_NODE_TYPE_NOTATION: lxb_dom_node_type_t = 12;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_FRAGMENT: lxb_dom_node_type_t = 11;
pub const LXB_DOM_NODE_TYPE_DOCUMENT_TYPE: lxb_dom_node_type_t = 10;
pub const LXB_DOM_NODE_TYPE_DOCUMENT: lxb_dom_node_type_t = 9;
pub const LXB_DOM_NODE_TYPE_COMMENT: lxb_dom_node_type_t = 8;
pub const LXB_DOM_NODE_TYPE_PROCESSING_INSTRUCTION: lxb_dom_node_type_t = 7;
pub const LXB_DOM_NODE_TYPE_ENTITY: lxb_dom_node_type_t = 6;
pub const LXB_DOM_NODE_TYPE_ENTITY_REFERENCE: lxb_dom_node_type_t = 5;
pub const LXB_DOM_NODE_TYPE_CDATA_SECTION: lxb_dom_node_type_t = 4;
pub const LXB_DOM_NODE_TYPE_TEXT: lxb_dom_node_type_t = 3;
pub const LXB_DOM_NODE_TYPE_ATTRIBUTE: lxb_dom_node_type_t = 2;
pub const LXB_DOM_NODE_TYPE_ELEMENT: lxb_dom_node_type_t = 1;
pub const LXB_DOM_NODE_TYPE_UNDEF: lxb_dom_node_type_t = 0;
pub type lxb_dom_node_t = lxb_dom_node;
pub type lxb_dom_document_t = lxb_dom_document;
pub type lxb_dom_document = php_lexbor_layout::LxbDomDocument<lxb_dom_document_type_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode, lexbor_mraw_t, lexbor_hash_t, lxb_dom_document_css_t>;
pub type lxb_dom_document_css_t = lxb_dom_document_css;
pub type lexbor_hash_t = lexbor_hash;
pub type lexbor_hash = php_lexbor_layout::LexborHash;
pub type lexbor_hash_entry_t = lexbor_hash_entry;
pub type lexbor_hash_entry = php_lexbor_layout::LexborHashEntry;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2V6<lxb_char_t>;
pub type lxb_dom_document_node_cb_t = php_lexbor_layout::LxbDomDocumentNodeCb<lxb_dom_document_t>;
pub type lxb_dom_node_cb_set_value_f = php_zend_layout::LxbDomNodeCbSetValueF<lxb_dom_node_t, lxb_char_t, lxb_status_t>;
pub type lxb_dom_node_cb_destroy_f = php_zend_layout::LxbDomNodeCbDestroyF<lxb_dom_node_t, lxb_status_t>;
pub type lxb_dom_node_cb_remove_f = php_zend_layout::LxbDomNodeCbRemoveF<lxb_dom_node_t, lxb_status_t>;
pub type lxb_dom_node_cb_insert_f = php_zend_layout::LxbDomNodeCbInsertF<lxb_dom_node_t, lxb_status_t>;
pub type lxb_dom_interface_destroy_f = php_zend_layout::LxbDomInterfaceDestroyF;
pub type lxb_dom_interface_t = ();
pub type lxb_dom_interface_clone_f = php_zend_layout::LxbDomInterfaceCloneF<lxb_dom_document_t>;
pub type lxb_dom_interface_create_f = php_zend_layout::LxbDomInterfaceCreateF<lxb_dom_document_t, lxb_tag_id_t, lxb_ns_id_t>;
pub type lxb_dom_element_t = lxb_dom_element;
pub type lxb_dom_element = php_lexbor_layout::LxbDomElement<lxb_dom_document_t, php_lexbor_layout::LexborStr, php_lexbor_layout::LexborAvlNode>;
pub type lxb_dom_element_custom_state_t = ::core::ffi::c_uint;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_CUSTOM: lxb_dom_element_custom_state_t = 3;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNCUSTOMIZED: lxb_dom_element_custom_state_t = 2;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_FAILED: lxb_dom_element_custom_state_t = 1;
pub const LXB_DOM_ELEMENT_CUSTOM_STATE_UNDEFINED: lxb_dom_element_custom_state_t = 0;
pub type lexbor_avl_node_t = lexbor_avl_node;
pub type lexbor_avl_node = php_lexbor_layout::LexborAvlNode;
pub type lxb_dom_attr_t = lxb_dom_attr;
pub type lxb_dom_attr = php_lexbor_layout::LxbDomAttr<lxb_dom_document_t, php_lexbor_layout::LexborStr, lxb_dom_element_t>;
pub type lexbor_str_t = php_lexbor_layout::LexborStr;
pub type lxb_dom_attr_id_t = uintptr_t;
pub type lxb_dom_document_type_t = lxb_dom_document_type;
pub type lxb_dom_document_type = php_lexbor_layout::NominalLxbDomDocumentType2<lexbor_mraw_t, lexbor_hash_t, lxb_dom_document_css_t>;
pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_DTYPE_XML: lxb_dom_document_dtype_t = 2;
pub const LXB_DOM_DOCUMENT_DTYPE_HTML: lxb_dom_document_dtype_t = 1;
pub const LXB_DOM_DOCUMENT_DTYPE_UNDEF: lxb_dom_document_dtype_t = 0;
pub type lxb_dom_document_cmode_t = ::core::ffi::c_uint;
pub const LXB_DOM_DOCUMENT_CMODE_LIMITED_QUIRKS: lxb_dom_document_cmode_t = 2;
pub const LXB_DOM_DOCUMENT_CMODE_QUIRKS: lxb_dom_document_cmode_t = 1;
pub const LXB_DOM_DOCUMENT_CMODE_NO_QUIRKS: lxb_dom_document_cmode_t = 0;
pub type lxb_dom_document_fragment = php_lexbor_layout::LxbDomDocumentFragmentV2<lxb_dom_node_t, lxb_dom_element_t>;
pub type lxb_dom_document_fragment_t = lxb_dom_document_fragment;
pub type lxb_dom_character_data = php_lexbor_layout::LxbDomCharacterDataV2<lxb_dom_node_t, lexbor_str_t>;
pub type lxb_dom_character_data_t = lxb_dom_character_data;
pub type lxb_dom_text = php_lexbor_layout::LxbDomText<lxb_dom_character_data_t>;
pub type lxb_dom_text_t = lxb_dom_text;
pub type lxb_dom_cdata_section = php_lexbor_layout::LxbDomCdataSection<lxb_dom_text_t>;
pub type lxb_dom_cdata_section_t = lxb_dom_cdata_section;
pub type lxb_dom_processing_instruction = php_lexbor_layout::LxbDomProcessingInstruction<lxb_dom_character_data_t, lexbor_str_t>;
pub type lxb_dom_processing_instruction_t = lxb_dom_processing_instruction;
pub type lxb_dom_comment = php_lexbor_layout::LxbDomCommentV3<lxb_dom_character_data_t>;
pub type lxb_dom_comment_t = lxb_dom_comment;
pub type lxb_dom_interface_constructor_f = php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, *mut ::core::ffi::c_void>;
pub type lxb_dom_interface_destructor_f = php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, *mut ::core::ffi::c_void>;
pub type lxb_html_document = php_lexbor_layout::NominalLxbHtmlDocument<lxb_dom_document_t, lxb_html_head_element_t, lxb_html_body_element_t, lxb_html_tree_t, lxb_dom_node_t>;
pub type lxb_html_document_opt_t = ::core::ffi::c_uint;
pub type lxb_html_document_ready_state_t = ::core::ffi::c_uint;
pub const LXB_HTML_DOCUMENT_READY_STATE_COMPLETE: lxb_html_document_ready_state_t = 3;
pub const LXB_HTML_DOCUMENT_READY_STATE_INTERACTIVE: lxb_html_document_ready_state_t = 2;
pub const LXB_HTML_DOCUMENT_READY_STATE_LOADING: lxb_html_document_ready_state_t = 1;
pub const LXB_HTML_DOCUMENT_READY_STATE_UNDEF: lxb_html_document_ready_state_t = 0;
pub type lxb_html_document_done_cb_f = php_zend_layout::LxbHtmlDocumentDoneCbF<lxb_html_document_t, lxb_status_t>;
pub type lxb_html_document_t = lxb_html_document;
pub type lxb_html_document_parse_cb_t = php_lexbor_layout::LxbHtmlDocumentParseCb<lxb_html_tree_t, lxb_dom_node_t>;
pub type lxb_html_document_parse_cb_f = php_zend_layout::LxbHtmlDocumentParseCbF<lxb_html_tree_t, lxb_dom_node_t, lxb_status_t>;
pub type lxb_html_body_element_t = lxb_html_body_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_body_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_element_t = lxb_html_element;
pub type lxb_html_element = php_lexbor_layout::LxbHtmlElement<lxb_dom_element_t>;
pub type lxb_html_head_element_t = lxb_html_head_element;
pub type lxb_html_head_element = php_lexbor_layout::LxbHtmlHeadElementV2<lxb_html_element_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_anchor_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_anchor_element_t = lxb_html_anchor_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_area_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_area_element_t = lxb_html_area_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_audio_element {
    pub media_element: lxb_html_media_element_t,
}
pub type lxb_html_media_element_t = lxb_html_media_element;
pub type lxb_html_media_element = php_lexbor_layout::LxbHtmlMediaElement<lxb_html_element_t>;
pub type lxb_html_audio_element_t = lxb_html_audio_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_br_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_br_element_t = lxb_html_br_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_base_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_base_element_t = lxb_html_base_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_button_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_button_element_t = lxb_html_button_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_canvas_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_canvas_element_t = lxb_html_canvas_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_d_list_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_d_list_element_t = lxb_html_d_list_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_data_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_data_element_t = lxb_html_data_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_data_list_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_data_list_element_t = lxb_html_data_list_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_details_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_details_element_t = lxb_html_details_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_dialog_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_dialog_element_t = lxb_html_dialog_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_directory_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_directory_element_t = lxb_html_directory_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_div_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_div_element_t = lxb_html_div_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_embed_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_embed_element_t = lxb_html_embed_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_field_set_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_field_set_element_t = lxb_html_field_set_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_font_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_font_element_t = lxb_html_font_element;
pub type lxb_html_form_element = php_lexbor_layout::LxbHtmlFormElementV2<lxb_html_element_t>;
pub type lxb_html_form_element_t = lxb_html_form_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_frame_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_frame_element_t = lxb_html_frame_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_frame_set_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_frame_set_element_t = lxb_html_frame_set_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_hr_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_hr_element_t = lxb_html_hr_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_heading_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_heading_element_t = lxb_html_heading_element;
pub type lxb_html_html_element = php_lexbor_layout::LxbHtmlHtmlElement<lxb_html_element_t>;
pub type lxb_html_html_element_t = lxb_html_html_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_iframe_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_iframe_element_t = lxb_html_iframe_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_image_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_image_element_t = lxb_html_image_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_input_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_input_element_t = lxb_html_input_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_li_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_li_element_t = lxb_html_li_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_label_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_label_element_t = lxb_html_label_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_legend_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_legend_element_t = lxb_html_legend_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_link_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_link_element_t = lxb_html_link_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_map_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_map_element_t = lxb_html_map_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_marquee_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_marquee_element_t = lxb_html_marquee_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_menu_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_menu_element_t = lxb_html_menu_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_meta_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_meta_element_t = lxb_html_meta_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_meter_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_meter_element_t = lxb_html_meter_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_mod_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_mod_element_t = lxb_html_mod_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_o_list_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_o_list_element_t = lxb_html_o_list_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_object_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_object_element_t = lxb_html_object_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_opt_group_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_opt_group_element_t = lxb_html_opt_group_element;
pub type lxb_html_option_element = php_lexbor_layout::LxbHtmlOptionElement<lxb_html_element_t>;
pub type lxb_html_option_element_t = lxb_html_option_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_output_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_output_element_t = lxb_html_output_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_paragraph_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_paragraph_element_t = lxb_html_paragraph_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_param_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_param_element_t = lxb_html_param_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_picture_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_picture_element_t = lxb_html_picture_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_pre_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_pre_element_t = lxb_html_pre_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_progress_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_progress_element_t = lxb_html_progress_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_quote_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_quote_element_t = lxb_html_quote_element;
pub type lxb_html_script_element = php_lexbor_layout::LxbHtmlScriptElement<lxb_html_element_t>;
pub type lxb_html_script_element_t = lxb_html_script_element;
pub type lxb_html_select_element = php_lexbor_layout::LxbHtmlSelectElement<lxb_html_element_t>;
pub type lxb_html_select_element_t = lxb_html_select_element;
pub type lxb_html_selectedcontent_element = php_lexbor_layout::LxbHtmlSelectedcontentElement<lxb_html_element_t>;
pub type lxb_html_selectedcontent_element_t = lxb_html_selectedcontent_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_search_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_search_element_t = lxb_html_search_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_slot_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_slot_element_t = lxb_html_slot_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_source_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_source_element_t = lxb_html_source_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_span_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_span_element_t = lxb_html_span_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_style_element {
    pub element: lxb_html_element_t,
    pub stylesheet: *mut ::core::ffi::c_void,
}
pub type lxb_html_style_element_t = lxb_html_style_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_caption_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_caption_element_t = lxb_html_table_caption_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_cell_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_cell_element_t = lxb_html_table_cell_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_col_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_col_element_t = lxb_html_table_col_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_element_t = lxb_html_table_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_row_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_row_element_t = lxb_html_table_row_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_table_section_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_table_section_element_t = lxb_html_table_section_element;
pub type lxb_html_template_element = php_lexbor_layout::LxbHtmlTemplateElement<lxb_html_element_t, lxb_dom_document_fragment_t>;
pub type lxb_html_template_element_t = lxb_html_template_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_text_area_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_text_area_element_t = lxb_html_text_area_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_time_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_time_element_t = lxb_html_time_element;
pub type lxb_html_title_element = php_lexbor_layout::LxbHtmlTitleElement<lxb_html_element_t, lexbor_str_t>;
pub type lxb_html_title_element_t = lxb_html_title_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_track_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_track_element_t = lxb_html_track_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_u_list_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_u_list_element_t = lxb_html_u_list_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_unknown_element {
    pub element: lxb_html_element_t,
}
pub type lxb_html_unknown_element_t = lxb_html_unknown_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_video_element {
    pub media_element: lxb_html_media_element_t,
}
pub type lxb_html_video_element_t = lxb_html_video_element;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
fn lxb_dom_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_element_interface_create(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_element_interface_destroy(interface as *mut lxb_dom_element_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_element_interface_destroy(interface as *mut lxb_html_element_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_text_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_text_interface_create(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_text_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_text_interface_destroy(interface as *mut lxb_dom_text_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_document_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_document_interface_create(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_document_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_document_interface_destroy(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_document_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_document_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_document_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_document_interface_destroy(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_comment_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_comment_interface_create(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_comment_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_comment_interface_destroy(interface as *mut lxb_dom_comment_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_document_type_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_document_type_interface_create(interface as *mut lxb_dom_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_dom_document_type_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_dom_document_type_interface_destroy(
        interface as *mut lxb_dom_document_type_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_anchor_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_anchor_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_anchor_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_anchor_element_interface_destroy(
        interface as *mut lxb_html_anchor_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_unknown_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_unknown_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_unknown_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_unknown_element_interface_destroy(
        interface as *mut lxb_html_unknown_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_area_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_area_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_area_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_area_element_interface_destroy(
        interface as *mut lxb_html_area_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_audio_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_audio_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_audio_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_audio_element_interface_destroy(
        interface as *mut lxb_html_audio_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_base_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_base_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_base_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_base_element_interface_destroy(
        interface as *mut lxb_html_base_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_quote_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_quote_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_quote_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_quote_element_interface_destroy(
        interface as *mut lxb_html_quote_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_body_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_body_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_body_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_body_element_interface_destroy(
        interface as *mut lxb_html_body_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_br_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_br_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_br_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_br_element_interface_destroy(interface as *mut lxb_html_br_element_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_button_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_button_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_button_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_button_element_interface_destroy(
        interface as *mut lxb_html_button_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_canvas_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_canvas_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_canvas_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_canvas_element_interface_destroy(
        interface as *mut lxb_html_canvas_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_caption_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_caption_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_caption_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_caption_element_interface_destroy(
        interface as *mut lxb_html_table_caption_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_col_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_col_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_col_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_col_element_interface_destroy(
        interface as *mut lxb_html_table_col_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_data_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_data_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_data_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_data_element_interface_destroy(
        interface as *mut lxb_html_data_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_data_list_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_data_list_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_data_list_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_data_list_element_interface_destroy(
        interface as *mut lxb_html_data_list_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_mod_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_mod_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_mod_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_mod_element_interface_destroy(
        interface as *mut lxb_html_mod_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_details_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_details_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_details_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_details_element_interface_destroy(
        interface as *mut lxb_html_details_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_dialog_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_dialog_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_dialog_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_dialog_element_interface_destroy(
        interface as *mut lxb_html_dialog_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_directory_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_directory_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_directory_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_directory_element_interface_destroy(
        interface as *mut lxb_html_directory_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_div_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_div_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_div_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_div_element_interface_destroy(
        interface as *mut lxb_html_div_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_d_list_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_d_list_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_d_list_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_d_list_element_interface_destroy(
        interface as *mut lxb_html_d_list_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_embed_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_embed_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_embed_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_embed_element_interface_destroy(
        interface as *mut lxb_html_embed_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_field_set_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_field_set_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_field_set_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_field_set_element_interface_destroy(
        interface as *mut lxb_html_field_set_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_font_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_font_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_font_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_font_element_interface_destroy(
        interface as *mut lxb_html_font_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_form_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_form_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_form_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_form_element_interface_destroy(
        interface as *mut lxb_html_form_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_frame_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_frame_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_frame_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_frame_element_interface_destroy(
        interface as *mut lxb_html_frame_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_frame_set_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_frame_set_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_frame_set_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_frame_set_element_interface_destroy(
        interface as *mut lxb_html_frame_set_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_heading_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_heading_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_heading_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_heading_element_interface_destroy(
        interface as *mut lxb_html_heading_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_head_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_head_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_head_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_head_element_interface_destroy(
        interface as *mut lxb_html_head_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_hr_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_hr_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_hr_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_hr_element_interface_destroy(interface as *mut lxb_html_hr_element_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_html_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_html_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_html_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_html_element_interface_destroy(
        interface as *mut lxb_html_html_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_iframe_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_iframe_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_iframe_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_iframe_element_interface_destroy(
        interface as *mut lxb_html_iframe_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_image_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_image_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_image_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_image_element_interface_destroy(
        interface as *mut lxb_html_image_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_input_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_input_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_input_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_input_element_interface_destroy(
        interface as *mut lxb_html_input_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_label_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_label_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_label_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_label_element_interface_destroy(
        interface as *mut lxb_html_label_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_legend_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_legend_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_legend_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_legend_element_interface_destroy(
        interface as *mut lxb_html_legend_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_li_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_li_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_li_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_li_element_interface_destroy(interface as *mut lxb_html_li_element_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_link_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_link_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_link_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_link_element_interface_destroy(
        interface as *mut lxb_html_link_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_pre_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_pre_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_pre_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_pre_element_interface_destroy(
        interface as *mut lxb_html_pre_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_map_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_map_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_map_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_map_element_interface_destroy(
        interface as *mut lxb_html_map_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_marquee_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_marquee_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_marquee_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_marquee_element_interface_destroy(
        interface as *mut lxb_html_marquee_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_menu_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_menu_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_menu_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_menu_element_interface_destroy(
        interface as *mut lxb_html_menu_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_meta_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_meta_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_meta_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_meta_element_interface_destroy(
        interface as *mut lxb_html_meta_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_meter_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_meter_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_meter_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_meter_element_interface_destroy(
        interface as *mut lxb_html_meter_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_object_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_object_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_object_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_object_element_interface_destroy(
        interface as *mut lxb_html_object_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_o_list_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_o_list_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_o_list_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_o_list_element_interface_destroy(
        interface as *mut lxb_html_o_list_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_opt_group_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_opt_group_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_opt_group_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_opt_group_element_interface_destroy(
        interface as *mut lxb_html_opt_group_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_option_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_option_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_option_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_option_element_interface_destroy(
        interface as *mut lxb_html_option_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_output_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_output_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_output_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_output_element_interface_destroy(
        interface as *mut lxb_html_output_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_paragraph_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_paragraph_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_paragraph_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_paragraph_element_interface_destroy(
        interface as *mut lxb_html_paragraph_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_param_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_param_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_param_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_param_element_interface_destroy(
        interface as *mut lxb_html_param_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_picture_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_picture_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_picture_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_picture_element_interface_destroy(
        interface as *mut lxb_html_picture_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_progress_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_progress_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_progress_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_progress_element_interface_destroy(
        interface as *mut lxb_html_progress_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_script_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_script_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_script_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_script_element_interface_destroy(
        interface as *mut lxb_html_script_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_search_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_search_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_search_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_search_element_interface_destroy(
        interface as *mut lxb_html_search_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_select_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_select_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_select_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_select_element_interface_destroy(
        interface as *mut lxb_html_select_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_selectedcontent_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_selectedcontent_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_selectedcontent_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_selectedcontent_element_interface_destroy(
        interface as *mut lxb_html_selectedcontent_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_slot_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_slot_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_slot_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_slot_element_interface_destroy(
        interface as *mut lxb_html_slot_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_source_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_source_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_source_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_source_element_interface_destroy(
        interface as *mut lxb_html_source_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_span_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_span_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_span_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_span_element_interface_destroy(
        interface as *mut lxb_html_span_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_style_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_style_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_style_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_style_element_interface_destroy(
        interface as *mut lxb_html_style_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_element_interface_destroy(
        interface as *mut lxb_html_table_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_section_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_section_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_section_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_section_element_interface_destroy(
        interface as *mut lxb_html_table_section_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_cell_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_cell_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_cell_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_cell_element_interface_destroy(
        interface as *mut lxb_html_table_cell_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_template_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_template_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_template_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_template_element_interface_destroy(
        interface as *mut lxb_html_template_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_text_area_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_text_area_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_text_area_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_text_area_element_interface_destroy(
        interface as *mut lxb_html_text_area_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_time_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_time_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_time_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_time_element_interface_destroy(
        interface as *mut lxb_html_time_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_title_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_title_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_title_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_title_element_interface_destroy(
        interface as *mut lxb_html_title_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_row_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_row_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_table_row_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_table_row_element_interface_destroy(
        interface as *mut lxb_html_table_row_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_track_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_track_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_track_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_track_element_interface_destroy(
        interface as *mut lxb_html_track_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_u_list_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_u_list_element_interface_create(
        interface as *mut lxb_html_document_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_u_list_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_u_list_element_interface_destroy(
        interface as *mut lxb_html_u_list_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_video_element_interface_create_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_video_element_interface_create(interface as *mut lxb_html_document_t)
        as *mut ::core::ffi::c_void;
    }
}
#[inline]
fn lxb_html_video_element_interface_destroy_wrapper(
    mut interface: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    return lxb_html_video_element_interface_destroy(
        interface as *mut lxb_html_video_element_t,
    ) as *mut ::core::ffi::c_void;
    }
}
static lxb_html_interface_res_constructors: php_zend_helpers::SyncStatic<php_zend_helpers::SyncStatic<[[lxb_dom_interface_constructor_f; 8]; 198]>> = php_zend_helpers::SyncStatic(php_zend_helpers::SyncStatic({
    [
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
            Some(lxb_dom_text_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_html_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
            Some(lxb_dom_document_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
            Some(lxb_dom_comment_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
            Some(lxb_dom_document_type_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_anchor_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_area_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_audio_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_base_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_quote_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_body_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_br_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_button_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_canvas_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_caption_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_col_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_col_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_data_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_data_list_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_mod_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_details_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_dialog_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_directory_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_div_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_d_list_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_embed_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_field_set_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_font_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_form_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_frame_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_frame_set_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_heading_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_head_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_hr_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_iframe_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_image_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_image_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_input_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_mod_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_label_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_legend_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_li_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_link_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_pre_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_map_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_marquee_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_menu_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_meta_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_meter_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_object_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_o_list_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_opt_group_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_option_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_output_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_paragraph_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_param_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_picture_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_pre_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_progress_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_quote_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_script_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_search_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_select_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_selectedcontent_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_slot_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_source_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_span_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_style_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_section_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_cell_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_template_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_text_area_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_unknown_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_section_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_cell_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_section_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_time_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_title_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_table_row_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_track_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_u_list_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_video_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_html_pre_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
            Some(lxb_dom_element_interface_create_wrapper),
        ],
    ]
}));
static lxb_html_interface_res_destructor: php_zend_helpers::SyncStatic<[[lxb_dom_interface_destructor_f; 8]; 198]> = php_zend_helpers::SyncStatic({
    [
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
            Some(lxb_dom_text_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_html_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
            Some(lxb_dom_document_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
            Some(lxb_dom_comment_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
            Some(lxb_dom_document_type_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_anchor_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_area_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_audio_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_base_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_quote_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_body_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_br_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_button_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_canvas_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_caption_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_col_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_col_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_data_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_data_list_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_mod_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_details_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_dialog_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_directory_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_div_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_d_list_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_embed_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_field_set_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_font_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_form_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_frame_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_frame_set_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_heading_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_head_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_hr_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_iframe_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_image_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_image_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_input_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_mod_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_label_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_legend_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_li_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_link_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_pre_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_map_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_marquee_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_menu_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_meta_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_meter_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_object_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_o_list_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_opt_group_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_option_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_output_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_paragraph_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_param_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_picture_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_pre_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_progress_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_quote_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_script_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_search_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_select_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_selectedcontent_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_slot_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_source_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_span_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_style_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_section_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_cell_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_template_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_text_area_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_unknown_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_section_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_cell_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_section_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_time_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_title_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_table_row_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_track_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_u_list_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_video_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
        [
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_html_pre_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
            Some(lxb_dom_element_interface_destroy_wrapper),
        ],
    ]
});
#[no_mangle]
pub extern "C" fn lxb_html_interface_create(
    mut document: *mut lxb_html_document_t,
    mut tag_id: lxb_tag_id_t,
    mut ns: lxb_ns_id_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut node: *mut lxb_dom_node_t = ::core::ptr::null_mut::<lxb_dom_node_t>();
    let mut domel: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    let mut unel: *mut lxb_html_unknown_element_t = ::core::ptr::null_mut::<
        lxb_html_unknown_element_t,
    >();
    if tag_id >= LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as lxb_tag_id_t {
        if ns == LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t {
            unel = lxb_html_unknown_element_interface_create(document);
            node = unel as *mut lxb_dom_node_t;
        } else if ns == LXB_NS_SVG as ::core::ffi::c_int as lxb_ns_id_t {
            domel = lxb_dom_element_interface_create(&raw mut (*document).dom_document);
            node = domel as *mut lxb_dom_node_t;
        } else {
            domel = lxb_dom_element_interface_create(&raw mut (*document).dom_document);
            node = domel as *mut lxb_dom_node_t;
        }
    } else if ns < LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_id_t {
        node = lxb_html_interface_res_constructors[tag_id as usize][ns as usize]
            .expect("non-null function pointer")(document as *mut ::core::ffi::c_void)
            as *mut lxb_dom_node_t;
    } else {
        domel = lxb_dom_element_interface_create(&raw mut (*document).dom_document);
        node = domel as *mut lxb_dom_node_t;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return NULL as *mut ::core::ffi::c_void;
    }
    (*node).local_name = tag_id as uintptr_t;
    (*node).ns = ns as uintptr_t;
    return node as *mut ::core::ffi::c_void;
    }
}
pub fn lxb_html_interface_clone(
    mut document: *mut lxb_dom_document_t,
    mut intrfc: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut node: *const lxb_dom_node_t = intrfc as *const lxb_dom_node_t;
    if php_zend_type_core::ptr_is_absent(document.is_null()) {
        document = (*node).owner_document;
    }
    match (*node).type_0 as ::core::ffi::c_uint {
        1 => {
            return lxb_html_interface_clone_element(
                document,
                intrfc as *const lxb_dom_element_t,
            ) as *mut ::core::ffi::c_void;
        }
        3 => {
            return lxb_dom_text_interface_clone(
                document,
                intrfc as *const lxb_dom_text_t,
            ) as *mut ::core::ffi::c_void;
        }
        7 => {
            return lxb_dom_processing_instruction_interface_clone(
                document,
                intrfc as *const lxb_dom_processing_instruction_t,
            ) as *mut ::core::ffi::c_void;
        }
        8 => {
            return lxb_dom_comment_interface_clone(
                document,
                intrfc as *const lxb_dom_comment_t,
            ) as *mut ::core::ffi::c_void;
        }
        9 => {
            return lxb_dom_document_interface_clone(
                document,
                intrfc as *const lxb_dom_document_t,
            ) as *mut ::core::ffi::c_void;
        }
        10 => {
            return lxb_dom_document_type_interface_clone(
                document,
                intrfc as *const lxb_dom_document_type_t,
            ) as *mut ::core::ffi::c_void;
        }
        _ => {
            return lxb_dom_node_interface_clone(document, node, false_0 != 0)
                as *mut ::core::ffi::c_void;
        }
    };
    }
}
fn lxb_html_interface_clone_element(
    mut document: *mut lxb_dom_document_t,
    mut element: *const lxb_dom_element_t,
) -> *mut lxb_dom_element_t {
    unsafe {
    let mut new: *mut lxb_dom_element_t = ::core::ptr::null_mut::<lxb_dom_element_t>();
    let mut node: *const lxb_dom_node_t = element as *mut lxb_dom_node_t;
    new = lxb_html_interface_create(
        document as *mut lxb_html_document_t,
        (*node).local_name as lxb_tag_id_t,
        (*node).ns as lxb_ns_id_t,
    ) as *mut lxb_dom_element_t;
    if php_zend_type_core::ptr_is_absent(new.is_null()) {
        return ::core::ptr::null_mut::<lxb_dom_element_t>();
    }
    if lxb_dom_element_interface_copy(new, element)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        return lxb_dom_element_interface_destroy(new);
    }
    return new;
    }
}
pub fn lxb_html_interface_destroy(
    mut intrfc: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    if php_zend_type_core::ptr_is_absent(intrfc.is_null()) {
        return NULL as *mut ::core::ffi::c_void;
    }
    let mut node: *mut lxb_dom_node_t = intrfc as *mut lxb_dom_node_t;
    match (*node).type_0 as ::core::ffi::c_uint {
        3 | 8 | 1 | 9 | 10 => {
            if (*node).local_name
                >= LXB_TAG__LAST_ENTRY as ::core::ffi::c_int as uintptr_t
            {
                if (*node).ns == LXB_NS_HTML as ::core::ffi::c_int as uintptr_t {
                    return lxb_html_unknown_element_interface_destroy(
                        intrfc as *mut lxb_html_unknown_element_t,
                    ) as *mut ::core::ffi::c_void
                } else if (*node).ns == LXB_NS_SVG as ::core::ffi::c_int as uintptr_t {
                    return lxb_dom_element_interface_destroy(
                        intrfc as *mut lxb_dom_element_t,
                    ) as *mut ::core::ffi::c_void
                } else {
                    return lxb_dom_element_interface_destroy(
                        intrfc as *mut lxb_dom_element_t,
                    ) as *mut ::core::ffi::c_void
                }
            } else {
                return lxb_html_interface_res_destructor[(*node).local_name
                        as usize][(*node).ns as usize]
                    .expect(
                        "non-null function pointer",
                    )(intrfc as *mut ::core::ffi::c_void) as *mut ::core::ffi::c_void
            }
        }
        2 => {
            return lxb_dom_attr_interface_destroy(intrfc as *mut lxb_dom_attr_t)
                as *mut ::core::ffi::c_void;
        }
        4 => {
            return lxb_dom_cdata_section_interface_destroy(
                intrfc as *mut lxb_dom_cdata_section_t,
            ) as *mut ::core::ffi::c_void;
        }
        11 => {
            return lxb_dom_document_fragment_interface_destroy(
                intrfc as *mut lxb_dom_document_fragment_t,
            ) as *mut ::core::ffi::c_void;
        }
        7 => {
            return lxb_dom_processing_instruction_interface_destroy(
                intrfc as *mut lxb_dom_processing_instruction_t,
            ) as *mut ::core::ffi::c_void;
        }
        _ => return NULL as *mut ::core::ffi::c_void,
    };
    }
}
