//! Reusable native OS drag-and-drop (`CF_HDROP` multi-file `DoDragDrop` on Windows).

use std::path::PathBuf;

/// Encodes one or more paths as a double-null-terminated UTF-16LE `DROPFILES` file list.
pub fn encode_hdrop_paths(paths: &[PathBuf]) -> Result<Vec<u16>, String> {
    if paths.is_empty() {
        return Err("Cannot build CF_HDROP payload from an empty file list".to_string());
    }
    let mut wide: Vec<u16> = Vec::new();
    for path in paths {
        let s = path.as_os_str();
        if s.is_empty() {
            return Err("Empty path in CF_HDROP payload".to_string());
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            wide.extend(s.encode_wide());
        }
        #[cfg(not(windows))]
        {
            wide.extend(s.to_string_lossy().encode_utf16());
        }
        wide.push(0);
    }
    wide.push(0); // Double null-terminator required by DROPFILES
    Ok(wide)
}

/// Validates that all paths exist as readable non-temporary files and strips Windows `\\?\` prefixes.
pub fn validate_draggable_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    if paths.is_empty() {
        return Err("No files provided for drag".to_string());
    }
    let mut resolved = Vec::with_capacity(paths.len());
    for p in paths {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.extension().and_then(|e| e.to_str()) == Some("tmp") || name.contains(".tmp.") {
            return Err(format!(
                "Refusing to drag temporary/incomplete file: {}",
                p.display()
            ));
        }
        if !p.exists() || !p.is_file() {
            return Err(format!("Target drag file does not exist: {}", p.display()));
        }
        std::fs::File::open(p).map_err(|e| {
            format!(
                "Target drag file is locked or unreadable ({}): {e}",
                p.display()
            )
        })?;
        let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        // Strip Windows \\?\ extended prefix so third-party DAWs accept CF_HDROP paths cleanly
        let s = canon.to_string_lossy();
        let cleaned = if let Some(stripped) = s.strip_prefix(r"\\?\") {
            PathBuf::from(stripped)
        } else {
            canon
        };
        resolved.push(cleaned);
    }
    Ok(resolved)
}

#[cfg(windows)]
mod win_dnd {
    use super::encode_hdrop_paths;
    use std::path::PathBuf;
    use windows::Win32::Foundation::{
        GlobalFree, BOOL, DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS,
        DV_E_FORMATETC, E_NOTIMPL, HGLOBAL, OLE_E_ADVISENOTSUPPORTED,
    };
    use windows::Win32::System::Com::{
        IAdviseSink, IDataObject, IDataObject_Impl, IEnumFORMATETC, DVASPECT_CONTENT, FORMATETC,
        STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
    };
    use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, OleUninitialize, CF_HDROP,
        DROPEFFECT, DROPEFFECT_COPY,
    };
    use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
    use windows::Win32::UI::Shell::{SHCreateStdEnumFmtEtc, DROPFILES};
    use windows_core::{implement, HRESULT, PCWSTR};

    #[implement(IDropSource)]
    struct PluginDropSource;

    impl IDropSource_Impl for PluginDropSource_Impl {
        fn QueryContinueDrag(
            &self,
            fescapepressed: BOOL,
            grfkeystate: MODIFIERKEYS_FLAGS,
        ) -> HRESULT {
            if fescapepressed.as_bool() {
                return DRAGDROP_S_CANCEL;
            }
            if (grfkeystate.0 & MK_LBUTTON.0) == 0 {
                return DRAGDROP_S_DROP;
            }
            windows::Win32::Foundation::S_OK
        }

        fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> HRESULT {
            DRAGDROP_S_USEDEFAULTCURSORS
        }
    }

    #[implement(IDataObject)]
    struct HdropDataObject {
        paths: Vec<PathBuf>,
    }

    impl HdropDataObject {
        fn hdrop_format() -> FORMATETC {
            FORMATETC {
                cfFormat: CF_HDROP.0,
                ptd: std::ptr::null_mut(),
                dwAspect: DVASPECT_CONTENT.0,
                lindex: -1,
                tymed: TYMED_HGLOBAL.0 as u32,
            }
        }

        fn build_hdrop_hglobal(&self) -> windows_core::Result<HGLOBAL> {
            let wide = encode_hdrop_paths(&self.paths)
                .map_err(|_| windows_core::Error::from(DV_E_FORMATETC))?;
            let header_size = std::mem::size_of::<DROPFILES>();
            let total_bytes = header_size + wide.len() * std::mem::size_of::<u16>();

            unsafe {
                let hmem = GlobalAlloc(GMEM_MOVEABLE, total_bytes)?;
                let ptr = GlobalLock(hmem) as *mut u8;
                if ptr.is_null() {
                    let _ = GlobalFree(hmem);
                    return Err(windows_core::Error::from(DV_E_FORMATETC));
                }
                let dropfiles = DROPFILES {
                    pFiles: header_size as u32,
                    pt: Default::default(),
                    fNC: BOOL(0),
                    fWide: BOOL(1),
                };
                std::ptr::write(ptr as *mut DROPFILES, dropfiles);
                std::ptr::copy_nonoverlapping(
                    wide.as_ptr() as *const u8,
                    ptr.add(header_size),
                    wide.len() * std::mem::size_of::<u16>(),
                );
                let _ = GlobalUnlock(hmem);
                Ok(hmem)
            }
        }
    }

    impl IDataObject_Impl for HdropDataObject_Impl {
        fn GetData(&self, pformatetcin: *const FORMATETC) -> windows_core::Result<STGMEDIUM> {
            if pformatetcin.is_null() {
                return Err(windows_core::Error::from(DV_E_FORMATETC));
            }
            let fmt = unsafe { &*pformatetcin };
            if fmt.cfFormat != CF_HDROP.0 || (fmt.tymed & (TYMED_HGLOBAL.0 as u32)) == 0 {
                return Err(windows_core::Error::from(DV_E_FORMATETC));
            }
            let hglobal = self.build_hdrop_hglobal()?;
            Ok(STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 { hGlobal: hglobal },
                pUnkForRelease: std::mem::ManuallyDrop::new(None),
            })
        }

        fn GetDataHere(
            &self,
            _pformatetc: *const FORMATETC,
            _pmedium: *mut STGMEDIUM,
        ) -> windows_core::Result<()> {
            Err(windows_core::Error::from(E_NOTIMPL))
        }

        fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
            if pformatetc.is_null() {
                return DV_E_FORMATETC;
            }
            let fmt = unsafe { &*pformatetc };
            if fmt.cfFormat == CF_HDROP.0 && (fmt.tymed & (TYMED_HGLOBAL.0 as u32)) != 0 {
                windows::Win32::Foundation::S_OK
            } else {
                DV_E_FORMATETC
            }
        }

        fn GetCanonicalFormatEtc(
            &self,
            _pformatectin: *const FORMATETC,
            pformatetcout: *mut FORMATETC,
        ) -> HRESULT {
            if !pformatetcout.is_null() {
                unsafe {
                    (*pformatetcout).ptd = std::ptr::null_mut();
                }
            }
            windows::Win32::Foundation::DATA_S_SAMEFORMATETC
        }

        fn SetData(
            &self,
            _pformatetc: *const FORMATETC,
            _pmedium: *const STGMEDIUM,
            _frelease: BOOL,
        ) -> windows_core::Result<()> {
            Err(windows_core::Error::from(E_NOTIMPL))
        }

        fn EnumFormatEtc(&self, _dwdirection: u32) -> windows_core::Result<IEnumFORMATETC> {
            let fmt = HdropDataObject::hdrop_format();
            unsafe { SHCreateStdEnumFmtEtc(&[fmt]) }
        }

        fn DAdvise(
            &self,
            _pformatetc: *const FORMATETC,
            _advf: u32,
            _padvsink: Option<&IAdviseSink>,
        ) -> windows_core::Result<u32> {
            Err(windows_core::Error::from(OLE_E_ADVISENOTSUPPORTED))
        }

        fn DUnadvise(&self, _dwconnection: u32) -> windows_core::Result<()> {
            Err(windows_core::Error::from(OLE_E_ADVISENOTSUPPORTED))
        }

        fn EnumDAdvise(
            &self,
        ) -> windows_core::Result<windows::Win32::System::Com::IEnumSTATDATA> {
            Err(windows_core::Error::from(OLE_E_ADVISENOTSUPPORTED))
        }
    }

    pub fn perform_ole_file_drag(paths: Vec<PathBuf>) -> Result<(), String> {
        unsafe {
            let _ = RegisterClipboardFormatW(PCWSTR::null());
            let hr_ole = OleInitialize(None);
            let need_uninit = hr_ole.is_ok();
            let data_obj: IDataObject = HdropDataObject { paths }.into();
            let drop_src: IDropSource = PluginDropSource.into();
            let mut effect = DROPEFFECT(0);
            let res = DoDragDrop(&data_obj, &drop_src, DROPEFFECT_COPY, &mut effect);
            if need_uninit {
                OleUninitialize();
            }
            if res == DRAGDROP_S_DROP || res == DRAGDROP_S_CANCEL || res.is_ok() {
                Ok(())
            } else {
                Err(format!(
                    "DoDragDrop failed with HRESULT 0x{:08x}",
                    res.0 as u32
                ))
            }
        }
    }
}

/// Initiates a native OS drag-and-drop operation for one or more files.
///
/// Must be called from the UI thread on Windows when initiating a mouse drag gesture.
pub fn start_native_file_drag(paths: &[PathBuf]) -> Result<(), String> {
    let validated = validate_draggable_files(paths)?;

    #[cfg(windows)]
    {
        win_dnd::perform_ole_file_drag(validated)
    }

    #[cfg(not(windows))]
    {
        let _ = validated;
        Err("Native Win32 CF_HDROP drag is only supported on Windows.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_multi_file_double_null_terminated_utf16_hdrop_list() {
        let paths = vec![
            PathBuf::from("sessions/test/drums.wav"),
            PathBuf::from("sessions/test/bass.wav"),
        ];
        let utf16 = encode_hdrop_paths(&paths).expect("valid multi-file path list");
        assert!(utf16.ends_with(&[0, 0]));
        let interior_nulls = utf16.iter().filter(|&&u| u == 0).count();
        assert_eq!(interior_nulls, 3);
    }

    #[test]
    fn rejects_empty_hdrop_path_list() {
        assert!(encode_hdrop_paths(&[]).is_err());
        assert!(validate_draggable_files(&[]).is_err());
    }

    #[test]
    fn validates_existing_files_strips_extended_prefix_and_rejects_tmp_or_dir() {
        assert!(validate_draggable_files(&[PathBuf::from("sessions/missing_track.wav")]).is_err());

        let dir = std::env::temp_dir().join("open_audio_dnd_test_dir");
        let _ = std::fs::create_dir_all(&dir);
        let dir_res = validate_draggable_files(&[dir.clone()]);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(dir_res.is_err());

        let tmp = std::env::temp_dir().join("open_audio_dnd_incomplete.tmp.wav");
        std::fs::write(&tmp, b"partial").expect("write tmp");
        let tmp_res = validate_draggable_files(&[tmp.clone()]);
        let _ = std::fs::remove_file(&tmp);
        assert!(tmp_res.is_err());

        let ext_tmp = std::env::temp_dir().join("open_audio_dnd_incomplete.tmp");
        std::fs::write(&ext_tmp, b"partial").expect("write .tmp");
        let ext_tmp_res = validate_draggable_files(&[ext_tmp.clone()]);
        let _ = std::fs::remove_file(&ext_tmp);
        assert!(ext_tmp_res.is_err());

        let valid = std::env::temp_dir().join("open_audio_dnd_valid_stem.wav");
        std::fs::write(&valid, b"RIFF").expect("write valid wav");
        let ok = validate_draggable_files(&[valid.clone()]).expect("valid file should pass");
        let _ = std::fs::remove_file(&valid);
        assert_eq!(ok.len(), 1);
        assert!(!ok[0].to_string_lossy().starts_with(r"\\?\"));
    }
}
