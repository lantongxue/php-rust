//! Build script for php-c2rust-imagick.
//!
//! Round 554: ImageMagick 6.9.12-98 Q16 (noble
//! libmagickwand-dev/libmagickcore-dev 8:6.9.12.98+dfsg1-5.2build2
//! debs unpacked under tmp/r554/root; the system has no
//! ImageMagick installed, only GraphicsMagick). The oracle
//! shared imagick.so links -lMagickWand-6.Q16 -lMagickCore-6.Q16
//! -lgomp (OpenMP, HAVE_OMP_PAUSE_RESOURCE_ALL) the same way.
//! LIBRARY_PATH (tmp/r554/env.sh) points the linker at the
//! unpacked tree; LD_LIBRARY_PATH does the same at runtime,
//! with MAGICK_CONFIGURE_PATH / MAGICK_CODER_MODULE_PATH /
//! MAGICK_FILTER_MODULE_PATH for the coder/filter modules and
//! config XML, both sides alike.

fn main() {
    println!("cargo:rustc-link-lib=MagickWand-6.Q16");
    println!("cargo:rustc-link-lib=MagickCore-6.Q16");
    println!("cargo:rustc-link-lib=gomp");
}
