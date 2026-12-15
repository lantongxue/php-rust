pub type zendtokentype = ::core::ffi::c_int;
pub const T_ERROR: zendtokentype = 412;
pub const T_BAD_CHARACTER: zendtokentype = 411;
pub const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 410;
pub const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 409;
pub const T_PIPE: zendtokentype = 408;
pub const T_POW_EQUAL: zendtokentype = 407;
pub const T_POW: zendtokentype = 406;
pub const T_COALESCE: zendtokentype = 405;
pub const T_ELLIPSIS: zendtokentype = 404;
pub const T_NS_SEPARATOR: zendtokentype = 403;
pub const T_PAAMAYIM_NEKUDOTAYIM: zendtokentype = 402;
pub const T_CURLY_OPEN: zendtokentype = 401;
pub const T_DOLLAR_OPEN_CURLY_BRACES: zendtokentype = 400;
pub const T_END_HEREDOC: zendtokentype = 399;
pub const T_START_HEREDOC: zendtokentype = 398;
pub const T_WHITESPACE: zendtokentype = 397;
pub const T_CLOSE_TAG: zendtokentype = 396;
pub const T_OPEN_TAG_WITH_ECHO: zendtokentype = 395;
pub const T_OPEN_TAG: zendtokentype = 394;
pub const T_DOC_COMMENT: zendtokentype = 393;
pub const T_COMMENT: zendtokentype = 392;
pub const T_DOUBLE_ARROW: zendtokentype = 391;
pub const T_NULLSAFE_OBJECT_OPERATOR: zendtokentype = 390;
pub const T_OBJECT_OPERATOR: zendtokentype = 389;
pub const T_VOID_CAST: zendtokentype = 388;
pub const T_UNSET_CAST: zendtokentype = 387;
pub const T_BOOL_CAST: zendtokentype = 386;
pub const T_OBJECT_CAST: zendtokentype = 385;
pub const T_ARRAY_CAST: zendtokentype = 384;
pub const T_STRING_CAST: zendtokentype = 383;
pub const T_DOUBLE_CAST: zendtokentype = 382;
pub const T_INT_CAST: zendtokentype = 381;
pub const T_DEC: zendtokentype = 380;
pub const T_INC: zendtokentype = 379;
pub const T_SR: zendtokentype = 378;
pub const T_SL: zendtokentype = 377;
pub const T_SPACESHIP: zendtokentype = 376;
pub const T_IS_GREATER_OR_EQUAL: zendtokentype = 375;
pub const T_IS_SMALLER_OR_EQUAL: zendtokentype = 374;
pub const T_IS_NOT_IDENTICAL: zendtokentype = 373;
pub const T_IS_IDENTICAL: zendtokentype = 372;
pub const T_IS_NOT_EQUAL: zendtokentype = 371;
pub const T_IS_EQUAL: zendtokentype = 370;
pub const T_BOOLEAN_AND: zendtokentype = 369;
pub const T_BOOLEAN_OR: zendtokentype = 368;
pub const T_COALESCE_EQUAL: zendtokentype = 367;
pub const T_SR_EQUAL: zendtokentype = 366;
pub const T_SL_EQUAL: zendtokentype = 365;
pub const T_XOR_EQUAL: zendtokentype = 364;
pub const T_OR_EQUAL: zendtokentype = 363;
pub const T_AND_EQUAL: zendtokentype = 362;
pub const T_MOD_EQUAL: zendtokentype = 361;
pub const T_CONCAT_EQUAL: zendtokentype = 360;
pub const T_DIV_EQUAL: zendtokentype = 359;
pub const T_MUL_EQUAL: zendtokentype = 358;
pub const T_MINUS_EQUAL: zendtokentype = 357;
pub const T_PLUS_EQUAL: zendtokentype = 356;
pub const T_ATTRIBUTE: zendtokentype = 355;
pub const T_NS_C: zendtokentype = 354;
pub const T_PROPERTY_C: zendtokentype = 353;
pub const T_FUNC_C: zendtokentype = 352;
pub const T_METHOD_C: zendtokentype = 351;
pub const T_TRAIT_C: zendtokentype = 350;
pub const T_CLASS_C: zendtokentype = 349;
pub const T_DIR: zendtokentype = 348;
pub const T_FILE: zendtokentype = 347;
pub const T_LINE: zendtokentype = 346;
pub const T_CALLABLE: zendtokentype = 345;
pub const T_ARRAY: zendtokentype = 344;
pub const T_LIST: zendtokentype = 343;
pub const T_NAMESPACE: zendtokentype = 342;
pub const T_IMPLEMENTS: zendtokentype = 341;
pub const T_EXTENDS: zendtokentype = 340;
pub const T_ENUM: zendtokentype = 339;
pub const T_INTERFACE: zendtokentype = 338;
pub const T_TRAIT: zendtokentype = 337;
pub const T_CLASS: zendtokentype = 336;
pub const T_HALT_COMPILER: zendtokentype = 335;
pub const T_EMPTY: zendtokentype = 334;
pub const T_ISSET: zendtokentype = 333;
pub const T_UNSET: zendtokentype = 332;
pub const T_VAR: zendtokentype = 331;
pub const T_READONLY: zendtokentype = 330;
pub const T_PUBLIC_SET: zendtokentype = 329;
pub const T_PROTECTED_SET: zendtokentype = 328;
pub const T_PRIVATE_SET: zendtokentype = 327;
pub const T_PUBLIC: zendtokentype = 326;
pub const T_PROTECTED: zendtokentype = 325;
pub const T_PRIVATE: zendtokentype = 324;
pub const T_FINAL: zendtokentype = 323;
pub const T_ABSTRACT: zendtokentype = 322;
pub const T_STATIC: zendtokentype = 321;
pub const T_GLOBAL: zendtokentype = 320;
pub const T_INSTEADOF: zendtokentype = 319;
pub const T_USE: zendtokentype = 318;
pub const T_THROW: zendtokentype = 317;
pub const T_FINALLY: zendtokentype = 316;
pub const T_CATCH: zendtokentype = 315;
pub const T_TRY: zendtokentype = 314;
pub const T_RETURN: zendtokentype = 313;
pub const T_CONST: zendtokentype = 312;
pub const T_FN: zendtokentype = 311;
pub const T_FUNCTION: zendtokentype = 310;
pub const T_GOTO: zendtokentype = 309;
pub const T_CONTINUE: zendtokentype = 308;
pub const T_BREAK: zendtokentype = 307;
pub const T_MATCH: zendtokentype = 306;
pub const T_DEFAULT: zendtokentype = 305;
pub const T_CASE: zendtokentype = 304;
pub const T_ENDSWITCH: zendtokentype = 303;
pub const T_SWITCH: zendtokentype = 302;
pub const T_AS: zendtokentype = 301;
pub const T_ENDDECLARE: zendtokentype = 300;
pub const T_DECLARE: zendtokentype = 299;
pub const T_ENDFOREACH: zendtokentype = 298;
pub const T_FOREACH: zendtokentype = 297;
pub const T_ENDFOR: zendtokentype = 296;
pub const T_FOR: zendtokentype = 295;
pub const T_ENDWHILE: zendtokentype = 294;
pub const T_WHILE: zendtokentype = 293;
pub const T_DO: zendtokentype = 292;
pub const T_ECHO: zendtokentype = 291;
pub const T_ENDIF: zendtokentype = 290;
pub const T_ELSE: zendtokentype = 289;
pub const T_ELSEIF: zendtokentype = 288;
pub const T_IF: zendtokentype = 287;
pub const T_EXIT: zendtokentype = 286;
pub const T_CLONE: zendtokentype = 285;
pub const T_NEW: zendtokentype = 284;
pub const T_INSTANCEOF: zendtokentype = 283;
pub const T_YIELD_FROM: zendtokentype = 282;
pub const T_YIELD: zendtokentype = 281;
pub const T_PRINT: zendtokentype = 280;
pub const T_LOGICAL_AND: zendtokentype = 279;
pub const T_LOGICAL_XOR: zendtokentype = 278;
pub const T_LOGICAL_OR: zendtokentype = 277;
pub const T_REQUIRE_ONCE: zendtokentype = 276;
pub const T_REQUIRE: zendtokentype = 275;
pub const T_EVAL: zendtokentype = 274;
pub const T_INCLUDE_ONCE: zendtokentype = 273;
pub const T_INCLUDE: zendtokentype = 272;
pub const T_NUM_STRING: zendtokentype = 271;
pub const T_STRING_VARNAME: zendtokentype = 270;
pub const T_CONSTANT_ENCAPSED_STRING: zendtokentype = 269;
pub const T_ENCAPSED_AND_WHITESPACE: zendtokentype = 268;
pub const T_INLINE_HTML: zendtokentype = 267;
pub const T_VARIABLE: zendtokentype = 266;
pub const T_NAME_QUALIFIED: zendtokentype = 265;
pub const T_NAME_RELATIVE: zendtokentype = 264;
pub const T_NAME_FULLY_QUALIFIED: zendtokentype = 263;
pub const T_STRING: zendtokentype = 262;
pub const T_DNUMBER: zendtokentype = 261;
pub const T_LNUMBER: zendtokentype = 260;
pub const T_NOELSE: zendtokentype = 259;
pub const PREC_ARROW_FUNCTION: zendtokentype = 258;
pub const ZENDUNDEF: zendtokentype = 257;
pub const ZENDerror: zendtokentype = 256;
pub const END: zendtokentype = 0;
pub const ZENDEMPTY: zendtokentype = -2;
#[no_mangle]
pub unsafe extern "C" fn get_token_type_name(
    mut token_type: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match token_type {
        260 => {
            return b"T_LNUMBER\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        261 => {
            return b"T_DNUMBER\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        262 => {
            return b"T_STRING\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        263 => {
            return b"T_NAME_FULLY_QUALIFIED\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        264 => {
            return b"T_NAME_RELATIVE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        265 => {
            return b"T_NAME_QUALIFIED\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        266 => {
            return b"T_VARIABLE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        267 => {
            return b"T_INLINE_HTML\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        268 => {
            return b"T_ENCAPSED_AND_WHITESPACE\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        269 => {
            return b"T_CONSTANT_ENCAPSED_STRING\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        270 => {
            return b"T_STRING_VARNAME\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        271 => {
            return b"T_NUM_STRING\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        272 => {
            return b"T_INCLUDE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        273 => {
            return b"T_INCLUDE_ONCE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        274 => {
            return b"T_EVAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        275 => {
            return b"T_REQUIRE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        276 => {
            return b"T_REQUIRE_ONCE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        277 => {
            return b"T_LOGICAL_OR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        278 => {
            return b"T_LOGICAL_XOR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        279 => {
            return b"T_LOGICAL_AND\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        280 => {
            return b"T_PRINT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        281 => {
            return b"T_YIELD\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        282 => {
            return b"T_YIELD_FROM\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        283 => {
            return b"T_INSTANCEOF\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        284 => {
            return b"T_NEW\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        285 => {
            return b"T_CLONE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        286 => {
            return b"T_EXIT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        287 => {
            return b"T_IF\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        288 => {
            return b"T_ELSEIF\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        289 => {
            return b"T_ELSE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        290 => {
            return b"T_ENDIF\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        291 => {
            return b"T_ECHO\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        292 => {
            return b"T_DO\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        293 => {
            return b"T_WHILE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        294 => {
            return b"T_ENDWHILE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        295 => {
            return b"T_FOR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        296 => {
            return b"T_ENDFOR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        297 => {
            return b"T_FOREACH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        298 => {
            return b"T_ENDFOREACH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        299 => {
            return b"T_DECLARE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        300 => {
            return b"T_ENDDECLARE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        301 => {
            return b"T_AS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        302 => {
            return b"T_SWITCH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        303 => {
            return b"T_ENDSWITCH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        304 => {
            return b"T_CASE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        305 => {
            return b"T_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        306 => {
            return b"T_MATCH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        307 => {
            return b"T_BREAK\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        308 => {
            return b"T_CONTINUE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        309 => {
            return b"T_GOTO\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        310 => {
            return b"T_FUNCTION\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        311 => {
            return b"T_FN\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        312 => {
            return b"T_CONST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        313 => {
            return b"T_RETURN\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        314 => {
            return b"T_TRY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        315 => {
            return b"T_CATCH\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        316 => {
            return b"T_FINALLY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        317 => {
            return b"T_THROW\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        318 => {
            return b"T_USE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        319 => {
            return b"T_INSTEADOF\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        320 => {
            return b"T_GLOBAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        321 => {
            return b"T_STATIC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        322 => {
            return b"T_ABSTRACT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        323 => {
            return b"T_FINAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        324 => {
            return b"T_PRIVATE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        325 => {
            return b"T_PROTECTED\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        326 => {
            return b"T_PUBLIC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        327 => {
            return b"T_PRIVATE_SET\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        328 => {
            return b"T_PROTECTED_SET\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        329 => {
            return b"T_PUBLIC_SET\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        330 => {
            return b"T_READONLY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        331 => {
            return b"T_VAR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        332 => {
            return b"T_UNSET\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        333 => {
            return b"T_ISSET\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        334 => {
            return b"T_EMPTY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        335 => {
            return b"T_HALT_COMPILER\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        336 => {
            return b"T_CLASS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        337 => {
            return b"T_TRAIT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        338 => {
            return b"T_INTERFACE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        339 => {
            return b"T_ENUM\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        340 => {
            return b"T_EXTENDS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        341 => {
            return b"T_IMPLEMENTS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        342 => {
            return b"T_NAMESPACE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        343 => {
            return b"T_LIST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        344 => {
            return b"T_ARRAY\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        345 => {
            return b"T_CALLABLE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        346 => {
            return b"T_LINE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        347 => {
            return b"T_FILE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        348 => {
            return b"T_DIR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        349 => {
            return b"T_CLASS_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        350 => {
            return b"T_TRAIT_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        351 => {
            return b"T_METHOD_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        352 => {
            return b"T_FUNC_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        353 => {
            return b"T_PROPERTY_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        354 => {
            return b"T_NS_C\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        355 => {
            return b"T_ATTRIBUTE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        356 => {
            return b"T_PLUS_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        357 => {
            return b"T_MINUS_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        358 => {
            return b"T_MUL_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        359 => {
            return b"T_DIV_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        360 => {
            return b"T_CONCAT_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        361 => {
            return b"T_MOD_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        362 => {
            return b"T_AND_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        363 => {
            return b"T_OR_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        364 => {
            return b"T_XOR_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        365 => {
            return b"T_SL_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        366 => {
            return b"T_SR_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        367 => {
            return b"T_COALESCE_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        368 => {
            return b"T_BOOLEAN_OR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        369 => {
            return b"T_BOOLEAN_AND\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        370 => {
            return b"T_IS_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        371 => {
            return b"T_IS_NOT_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        372 => {
            return b"T_IS_IDENTICAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        373 => {
            return b"T_IS_NOT_IDENTICAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        374 => {
            return b"T_IS_SMALLER_OR_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        375 => {
            return b"T_IS_GREATER_OR_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        376 => {
            return b"T_SPACESHIP\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        377 => {
            return b"T_SL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        378 => {
            return b"T_SR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        379 => {
            return b"T_INC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        380 => {
            return b"T_DEC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        381 => {
            return b"T_INT_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        382 => {
            return b"T_DOUBLE_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        383 => {
            return b"T_STRING_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        384 => {
            return b"T_ARRAY_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        385 => {
            return b"T_OBJECT_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        386 => {
            return b"T_BOOL_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        387 => {
            return b"T_UNSET_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        388 => {
            return b"T_VOID_CAST\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        389 => {
            return b"T_OBJECT_OPERATOR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        390 => {
            return b"T_NULLSAFE_OBJECT_OPERATOR\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        391 => {
            return b"T_DOUBLE_ARROW\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        392 => {
            return b"T_COMMENT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        393 => {
            return b"T_DOC_COMMENT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        394 => {
            return b"T_OPEN_TAG\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        395 => {
            return b"T_OPEN_TAG_WITH_ECHO\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        396 => {
            return b"T_CLOSE_TAG\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        397 => {
            return b"T_WHITESPACE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        398 => {
            return b"T_START_HEREDOC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        399 => {
            return b"T_END_HEREDOC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        400 => {
            return b"T_DOLLAR_OPEN_CURLY_BRACES\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        401 => {
            return b"T_CURLY_OPEN\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        402 => {
            return b"T_DOUBLE_COLON\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        403 => {
            return b"T_NS_SEPARATOR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        404 => {
            return b"T_ELLIPSIS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        405 => {
            return b"T_COALESCE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        406 => {
            return b"T_POW\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        407 => {
            return b"T_POW_EQUAL\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        408 => {
            return b"T_PIPE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        409 => {
            return b"T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        410 => {
            return b"T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        411 => {
            return b"T_BAD_CHARACTER\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {}
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
