//! PHP ext/dom (37 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libxml2 and lexbor. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod dom_core;
pub mod ext_dom_attr;
pub mod ext_dom_cdatasection;
pub mod ext_dom_characterdata;
pub mod ext_dom_comment;
pub mod ext_dom_css_selectors;
pub mod ext_dom_document;
pub mod ext_dom_documentfragment;
pub mod ext_dom_documenttype;
pub mod ext_dom_dom_iterators;
pub mod ext_dom_domexception;
pub mod ext_dom_domimplementation;
pub mod ext_dom_element;
pub mod ext_dom_entity;
pub mod ext_dom_entityreference;
pub mod ext_dom_html5_parser;
pub mod ext_dom_html5_serializer;
pub mod ext_dom_html_collection;
pub mod ext_dom_html_document;
pub mod ext_dom_infra;
pub mod ext_dom_inner_outer_html_mixin;
pub mod ext_dom_namednodemap;
pub mod ext_dom_namespace_compat;
pub mod ext_dom_node;
pub mod ext_dom_nodelist;
pub mod ext_dom_notation;
pub mod ext_dom_obj_map;
pub mod ext_dom_php_dom;
pub mod ext_dom_private_data;
pub mod ext_dom_processinginstruction;
pub mod ext_dom_selectors_adapted;
pub mod ext_dom_text;
pub mod ext_dom_token_list;
pub mod ext_dom_tree;
pub mod ext_dom_xml_document;
pub mod ext_dom_xml_serializer;
pub mod ext_dom_xpath;
pub mod ext_dom_xpath_callbacks;
