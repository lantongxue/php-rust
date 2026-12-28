//! Round-554 Imagick (PECL imagick 3.8.1, 6e058f2) translation.
//!
//! 9 C translation units of imagick (imagick_file.c,
//! imagick_class.c, imagickdraw_class.c, imagickpixel_class.c,
//! imagickpixeliterator_class.c, imagick_helpers.c, imagick.c,
//! imagickkernel_class.c, shim_im6_to_im7.c), c2rust-translated
//! from the oracle build's compile commands (shared imagick.so
//! via phpize against the php-src oracle, --with-imagick pointing
//! at the unpacked noble ImageMagick 6.9.12-98 Q16 tree:
//! IM_MAGICKWAND_HEADER_STYLE_SIX, IM_MAGICK_LIB_BUILD_NUMBER 98,
//! HAVE_OMP_PAUSE_RESOURCE_ALL, -fopenmp,
//! MAGICKCORE_HDRI_ENABLE=0, MAGICKCORE_QUANTUM_DEPTH=16).
//! shim_im6_to_im7.c is empty under ImageMagick 6 (the whole TU
//! is #if MagickLibVersion >= 0x700), so its module is empty,
//! exactly as the oracle object is. Own crate at opt-level 0
//! like crates/apcu. Symbols resolve through extern "C" like
//! the other split crates; the only local helper is the valist
//! copy (verbatim from crates/apcu). MagickWand/MagickCore are
//! linked from build.rs, as the oracle .so links them.
//!
//! The harness registers the module statically after apcu
//! (oracle loads redis.so, apcu.so, then imagick.so; imagick
//! #70, 71 modules), inits globals + the ini table Once in
//! INI_INIT, and re-runs MINIT per request to re-register the
//! 10 classes (Imagick, ImagickDraw, ImagickPixel,
//! ImagickPixelIterator, ImagickKernel + 5 exceptions) and the
//! class constants, with MagickWandGenesis and the version
//! check guarded once inside zm_startup_imagick. RINIT
//! (zm_activate_imagick: progress callback reset, single-thread
//! resource limit) runs per request, RSHUTDOWN
//! (zm_deactivate_imagick: progress callback cleanup) in
//! request_tail; MSHUTDOWN (MagickWandTerminus) is process-exit
//! only, like redis/apcu. No module functions and no module
//! constants in the C entry (0/0 in reflection), 6 imagick.*
//! ini entries.

pub mod valist;
pub mod imagick_core;
pub mod ext_imagick_imagick_file;
pub mod ext_imagick_imagick_class;
pub mod ext_imagick_imagickdraw_class;
pub mod ext_imagick_imagickpixel_class;
pub mod ext_imagick_imagickpixeliterator_class;
pub mod ext_imagick_imagick_helpers;
pub mod ext_imagick_imagick;
pub mod ext_imagick_imagickkernel_class;
pub mod ext_imagick_shim_im6_to_im7;
