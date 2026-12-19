//! Low-level API for VESA Display Identification Data (DisplayID) version 2.
//!
//! The library implements DisplayID version 2.1, available at:
//! <https://vesa.org/vesa-standards/>
use std::marker::PhantomData;

use libdisplay_info_derive::FFIFrom;

use crate::{edid::ExtensionRef, ffi};

pub struct DisplayId2<'ext> {
    display_id: *const ffi::displayid2::di_displayid2,
    phantom: PhantomData<&'ext ()>,
}

impl<'ext> DisplayId2<'ext> {
    /// Get a DisplayID v2 extension block
    ///
    /// Returns `None` if the extension block tag is not [DisplayId](crate::edid::ExtensionTag::DisplayId) or if
    /// the block does not contain a version 2 DisplayID blob.
    pub fn from_extension(extensions: &'ext ExtensionRef) -> Option<DisplayId2<'ext>> {
        let display_id = unsafe { ffi::edid::di_edid_ext_get_displayid2(extensions.as_ptr()) };

        if display_id.is_null() {
            None
        } else {
            Some(Self {
                display_id: display_id as *const ffi::displayid2::di_displayid2,
                phantom: PhantomData,
            })
        }
    }

    /// Get the DisplayID v2 revision.
    pub fn revision(&self) -> i32 {
        unsafe { ffi::displayid2::di_displayid2_get_revision(self.display_id) }
    }

    /// Get DisplayID v2 data blocks.
    #[cfg(feature = "v0_4")]
    pub fn data_blocks(&self) -> &[DataBlockRef] {
        let data_blocks =
            unsafe { ffi::displayid2::di_displayid2_get_data_blocks(self.display_id) };

        let mut len = 0;
        while !unsafe { *data_blocks.offset(len) }.is_null() {
            len += 1;
        }

        unsafe { std::slice::from_raw_parts(data_blocks as *const DataBlockRef, len as usize) }
    }

    /// Get the DisplayID v2 product primary use case.
    pub fn product_primary_use_case(&self) -> PrimaryUseCase {
        PrimaryUseCase::from(unsafe {
            ffi::displayid2::di_displayid2_get_product_primary_use_case(self.display_id)
        })
    }
}

/// Product primary use case identifier, defined in table 2-3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, FFIFrom)]
#[ffi(ffi::displayid2::di_displayid2_product_primary_use_case)]
#[repr(u32)]
pub enum PrimaryUseCase {
    Extension = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_EXTENSION,
    Test = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_TEST,
    Generic = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_GENERIC,
    TV = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_TV,
    DesktopProductivity = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_DESKTOP_PRODUCTIVITY,
    DesktopGaming = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_DESKTOP_GAMING,
    Presentation = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_PRESENTATION,
    HMDVR = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_HMD_VR,
    HMDAR = ffi::displayid2::di_displayid2_product_primary_use_case_DI_DISPLAYID2_PRODUCT_PRIMARY_USE_CASE_HMD_AR,
}

/// DisplayID v2 data block tag.
#[cfg(feature = "v0_4")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FFIFrom)]
#[ffi(ffi::displayid2::di_displayid2_data_block_tag)]
#[repr(u32)]
pub enum DataBlockTag {
    ProductId = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_PRODUCT_ID,
    DisplayParams =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_DISPLAY_PARAMS,
    TypeVIITiming =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_TYPE_VII_TIMING,
    TypeVIIITiming =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_TYPE_VIII_TIMING,
    TypeIXTiming =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_TYPE_IX_TIMING,
    DynTimingRangeLimits = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_DYN_TIMING_RANGE_LIMITS,
    DisplayInterfaceFeatures = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_DISPLAY_INTERFACE_FEATURES,
    StereoDisplayInterface = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_STEREO_DISPLAY_INTERFACE,
    TiledDisplayTopo =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_TILED_DISPLAY_TOPO,
    ContainerId =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_CONTAINERID,
    TypeXTiming =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_TYPE_X_TIMING,
    AdaptiveSync =
        ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_ADAPTIVE_SYNC,
    ArvrHmd = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_ARVR_HMD,
    ArvrLayer = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_ARVR_LAYER,
    Cta861 = ffi::displayid2::di_displayid2_data_block_tag_DI_DISPLAYID2_DATA_BLOCK_CTA861,
}

/// A DisplayID v2 data block.
#[cfg(feature = "v0_4")]
#[repr(transparent)]
pub struct DataBlockRef(*const ffi::displayid2::di_displayid2_data_block);

#[cfg(feature = "v0_4")]
impl DataBlockRef {
    /// Get a DisplayID v2 data block tag.
    pub fn tag(&self) -> DataBlockTag {
        DataBlockTag::from(unsafe { ffi::displayid2::di_displayid2_data_block_get_tag(self.0) })
    }

    /// Get CTA data blocks from a DisplayID v2 CTA-861 data block.
    ///
    /// Returns `None` if the data block tag isn't CTA-861.
    pub fn cta_data_blocks(&self) -> Option<&[crate::cta::DataBlockRef]> {
        let data_blocks =
            unsafe { ffi::displayid2::di_displayid2_data_block_get_cta_data_blocks(self.0) };

        if data_blocks.is_null() {
            None
        } else {
            let mut len = 0;
            while !unsafe { *data_blocks.offset(len) }.is_null() {
                len += 1;
            }

            Some(unsafe {
                std::slice::from_raw_parts(
                    data_blocks as *const crate::cta::DataBlockRef,
                    len as usize,
                )
            })
        }
    }
}
