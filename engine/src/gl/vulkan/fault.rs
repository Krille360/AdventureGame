//! What there is to say when the driver has given up. After that nothing can be drawn any more, and nobody but the card knows
//! why, so it is asked: some drivers tell at which address it stumbled (`VK_EXT_device_fault`), and NVIDIA's tells how
//! far it had come (`VK_NV_device_diagnostic_checkpoints`). The second costs a little, and is only used by somebody whose
//! driver has given up before.
use super::sys::*;
use std::cell::RefCell;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

static GONE: AtomicBool = AtomicBool::new(false);
/// Whether the driver has given up. Then nothing in Vulkan may be asked for any more.
pub fn lost() -> bool {
    GONE.load(Ordering::Relaxed)
}
/// Whoever can be asked. It lies beside the card, which is in use when something goes wrong with it.
pub(super) struct Witness {
    pub device: Handle,
    pub queue: Handle,
    pub fault: Option<Fault>,
    pub trail: Option<Trail>,
    /// What has been drawn so far, each thing once. The card is given its number.
    pub names: Vec<String>,
}
thread_local!(static WITNESS: RefCell<Option<Witness>> = const { RefCell::new(None) });
pub(super) fn watch(w: Witness) {
    WITNESS.with(|h| *h.borrow_mut() = Some(w));
}
/// Has the card remember that it has come here.
pub(super) fn step(list: Handle, what: String) {
    WITNESS.with(|h| {
        let mut h = h.borrow_mut();
        let Some(Witness { trail: Some(t), names, .. }) = h.as_mut() else { return };
        let i = names.iter().position(|n| *n == what).unwrap_or_else(|| {
            names.push(what);
            names.len() - 1
        });
        unsafe { (t.CmdSetCheckpointNV)(list, (i + 1) as *const c_void) };
    })
}
/// Everything the driver has to say about it.
pub(super) fn story() -> String {
    GONE.store(true, Ordering::Relaxed);
    WITNESS.with(|h| {
        let Ok(h) = h.try_borrow() else { return String::new() };
        let Some(w) = h.as_ref() else { return String::new() };
        let mut out = String::new();
        if let Some(t) = &w.trail {
            let l: Vec<CheckpointDataNV> = super::all(|n, p| {
                unsafe { (t.GetQueueCheckpointDataNV)(w.queue, n, p) };
                0
            });
            out += &way(&l.iter().map(|c| (c.stage, c.pCheckpointMarker as usize)).collect::<Vec<_>>(), &w.names);
        }
        if let Some(f) = &w.fault {
            let mut n = DeviceFaultCountsEXT::default();
            if unsafe { (f.GetDeviceFaultInfoEXT)(w.device, &mut n, null_mut()) } < 0 {
                return out;
            }
            n.vendorBinarySize = 0;
            let mut places = vec![DeviceFaultAddressInfoEXT::default(); n.addressInfoCount as usize];
            let mut more = vec![DeviceFaultVendorInfoEXT::default(); n.vendorInfoCount as usize];
            let mut i = DeviceFaultInfoEXT { pAddressInfos: if places.is_empty() { null_mut() } else { places.as_mut_ptr() }, pVendorInfos: if more.is_empty() { null_mut() } else { more.as_mut_ptr() }, ..Default::default() };
            if unsafe { (f.GetDeviceFaultInfoEXT)(w.device, &mut n, &mut i) } >= 0 {
                places.truncate(n.addressInfoCount as usize);
                more.truncate(n.vendorInfoCount as usize);
                out += &reason(&i.description, &places, &more);
            }
        }
        out
    })
}
/// How far the card had come: what it had begun with, and what it was done with.
fn way(l: &[(u32, usize)], names: &[String]) -> String {
    l.iter().map(|(stage, i)| {
        let what = i.checked_sub(1).and_then(|i| names.get(i)).map_or("something unknown", |n| n);
        match *stage {
            PIPELINE_STAGE_TOP_OF_PIPE_BIT => format!(" It had come to: {what}."),
            PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT => format!(" It was done with everything before: {what}."),
            s => format!(" At {s:#x}: {what}."),
        }
    }).collect()
}
fn text(l: &[c_char; 256]) -> String {
    // the driver ends it with a nought, and if it does not, there is one after what fits
    let mut l = *l;
    l[255] = 0;
    unsafe { CStr::from_ptr(l.as_ptr()) }.to_string_lossy().trim().to_string()
}
/// What it stumbled over.
fn reason(about: &[c_char; 256], places: &[DeviceFaultAddressInfoEXT], more: &[DeviceFaultVendorInfoEXT]) -> String {
    let about = text(about);
    let mut out = if about.is_empty() { String::new() } else { format!(" The driver says: {about}.") };
    for p in places.iter().filter(|p| p.addressType != 0) {
        let what = ["", "could not read", "could not write", "could not run what lies", "was at a place it does not know", "was at a place that does not exist", "went wrong where it was"].get(p.addressType as usize).unwrap_or(&"did something unknown");
        out += &format!(" It {what} at {:#x} (within {:#x}).", p.reportedAddress, p.addressPrecision.max(1));
    }
    for m in more {
        out += &format!(" {} ({:#x}, {:#x}).", text(&m.description), m.vendorFaultCode, m.vendorFaultData);
    }
    out
}

#[test]
fn what_the_card_says_can_be_read() {
    let word = |t: &str| std::array::from_fn(|i| t.as_bytes().get(i).copied().unwrap_or(0) as c_char);
    let names = ["scene into 2 pictures".to_string(), "post into 1 picture".to_string()];
    assert_eq!(way(&[(1, 2), (8192, 1), (1, 9), (1, 0)], &names), " It had come to: post into 1 picture. It was done with everything before: scene into 2 pictures. It had come to: something unknown. It had come to: something unknown.");
    let at = |kind, place| DeviceFaultAddressInfoEXT { addressType: kind, reportedAddress: place, addressPrecision: 16 };
    let said = reason(&word("Shader fault"), &[at(4, 0x2000_0000_0000), at(0, 5), at(77, 1)], &[DeviceFaultVendorInfoEXT { description: word("Warp exception"), vendorFaultCode: 9, vendorFaultData: 10 }]);
    assert_eq!(said, " The driver says: Shader fault. It was at a place it does not know at 0x200000000000 (within 0x10). It did something unknown at 0x1 (within 0x10). Warp exception (0x9, 0xa).");
    // one that fills all of it is cut, and one that says nothing says nothing
    assert_eq!(text(&word(&"x".repeat(300))).len(), 255);
    assert_eq!(reason(&word(""), &[], &[]), "");
}
