#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_html_entity_entry {
    pub name: *mut ::core::ffi::c_char,
    pub code: ::core::ffi::c_int,
}
pub type mbfl_html_entity_entry = _mbfl_html_entity_entry;
#[no_mangle]
pub static mbfl_html_entity_list: php_zend_helpers::SyncStatic<[mbfl_html_entity_entry; 253]> = php_zend_helpers::SyncStatic([
    _mbfl_html_entity_entry {
        name: b"quot\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 34 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"amp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 38 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 60 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"gt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 62 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"nbsp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 160 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"iexcl\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 161 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"cent\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 162 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"pound\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 163 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"curren\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 164 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"yen\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 165 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"brvbar\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 166 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 167 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"uml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 168 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"copy\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 169 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ordf\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 170 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"laquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 171 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"not\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 172 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"shy\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 173 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"reg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 174 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"macr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 175 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"deg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 176 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"plusmn\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 177 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sup2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 178 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sup3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 179 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"acute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 180 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"micro\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 181 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"para\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 182 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"middot\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 183 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"cedil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 184 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sup1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 185 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ordm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 186 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"raquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 187 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"frac14\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 188 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"frac12\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 189 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"frac34\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 190 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"iquest\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 191 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Agrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 192 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Aacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 193 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Acirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 194 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Atilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 195 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Auml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 196 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Aring\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 197 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"AElig\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 198 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ccedil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 199 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Egrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 200 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Eacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 201 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ecirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 202 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Euml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 203 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Igrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 204 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Iacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 205 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Icirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 206 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Iuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 207 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ETH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 208 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ntilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 209 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ograve\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 210 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Oacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 211 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ocirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 212 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Otilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 213 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ouml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 214 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"times\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 215 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Oslash\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 216 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ugrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 217 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Uacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 218 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Ucirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 219 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Uuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 220 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Yacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 221 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"THORN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 222 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"szlig\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 223 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"agrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 224 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"aacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 225 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"acirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 226 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"atilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 227 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"auml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 228 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"aring\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 229 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"aelig\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 230 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ccedil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 231 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"egrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 232 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"eacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 233 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ecirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 234 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"euml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 235 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"igrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 236 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"iacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 237 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"icirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 238 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"iuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 239 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"eth\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 240 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ntilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 241 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ograve\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 242 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"oacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 243 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ocirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 244 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"otilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 245 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ouml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 246 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"divide\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 247 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"oslash\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 248 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ugrave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 249 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"uacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 250 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ucirc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 251 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"uuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 252 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"yacute\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 253 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"thorn\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 254 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"yuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 255 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"OElig\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 338 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"oelig\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 339 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Scaron\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 352 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"scaron\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 353 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Yuml\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 376 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"fnof\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 402 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"circ\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 710 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"tilde\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 732 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Alpha\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 913 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Beta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 914 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Gamma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 915 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Delta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 916 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Epsilon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 917 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Zeta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 918 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Eta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 919 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Theta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 920 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Iota\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 921 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Kappa\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 922 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Lambda\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 923 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Mu\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 924 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Nu\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 925 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Xi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 926 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Omicron\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 927 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Pi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 928 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Rho\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 929 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Sigma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 931 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Tau\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 932 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Upsilon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 933 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Phi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 934 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Chi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 935 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Psi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 936 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Omega\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 937 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"alpha\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 945 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"beta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 946 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"gamma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 947 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"delta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 948 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"epsilon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 949 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"zeta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 950 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"eta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 951 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"theta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 952 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"iota\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 953 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"kappa\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 954 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lambda\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 955 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"mu\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 956 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"nu\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 957 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"xi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 958 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"omicron\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 959 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"pi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 960 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rho\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 961 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sigmaf\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 962 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sigma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 963 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"tau\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 964 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"upsilon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 965 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"phi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 966 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"chi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 967 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"psi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 968 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"omega\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 969 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"thetasym\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 977 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"upsih\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 978 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"piv\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 982 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ensp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8194 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"emsp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8195 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"thinsp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8201 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"zwnj\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8204 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"zwj\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8205 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lrm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8206 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rlm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8207 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ndash\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8211 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"mdash\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8212 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lsquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8216 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rsquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8217 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sbquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8218 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ldquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8220 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rdquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8221 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"bdquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8222 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"dagger\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8224 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Dagger\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8225 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"bull\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8226 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"hellip\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8230 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"permil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8240 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"prime\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8242 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"Prime\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8243 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lsaquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8249 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rsaquo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8250 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"oline\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8254 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"frasl\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8260 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"euro\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8364 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"weierp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8472 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"image\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8465 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"real\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8476 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"trade\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8482 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"alefsym\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8501 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"larr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8592 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"uarr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8593 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rarr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8594 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"darr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8595 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"harr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8596 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"crarr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8629 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lArr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8656 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"uArr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8657 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rArr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8658 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"dArr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8659 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"hArr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8660 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"forall\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8704 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"part\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8706 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"exist\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8707 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"empty\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8709 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"nabla\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8711 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"isin\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8712 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"notin\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8713 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ni\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8715 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"prod\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8719 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sum\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8721 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"minus\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8722 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lowast\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8727 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"radic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8730 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"prop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8733 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"infin\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8734 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8736 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"and\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8743 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"or\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8744 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"cap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8745 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"cup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8746 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"int\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8747 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"there4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8756 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sim\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8764 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"cong\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8773 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"asymp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8776 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ne\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8800 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"equiv\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8801 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"le\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8804 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"ge\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8805 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sub\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8834 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8835 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"nsub\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8836 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sube\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8838 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"supe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8839 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"oplus\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8853 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"otimes\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8855 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"perp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8869 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"sdot\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8901 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lceil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8968 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rceil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8969 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lfloor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8970 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rfloor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 8971 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"lang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9001 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"rang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9002 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"loz\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9674 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"spades\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9824 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"clubs\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9827 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"hearts\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9829 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: b"diams\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        code: 9830 as ::core::ffi::c_int,
    },
    _mbfl_html_entity_entry {
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        code: -(1 as ::core::ffi::c_int),
    },
]);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
