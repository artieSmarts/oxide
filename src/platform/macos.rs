//! macOS native windowing implementation using Objective-C FFI
//! Provides functions to create an NSWindow and run NSApplication event loop.
//! No external dependencies; uses raw FFI calls.

use crate::missing_types::{
    initialize_desktop_capture_macos, metal_get_default_device, sysctlbyname, sysctlbyname_u32,
};
use std::ffi::CString;
use std::os::raw::{c_char, c_void};
use std::ptr;

unsafe extern "C" {
    // Objective-C runtime functions
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    pub fn objc_msgSend(receiver: *mut c_void, selector: *mut c_void, ...) -> *mut c_void;
    fn objc_msgSend_fpret(receiver: *mut c_void, selector: *mut c_void, ...) -> f64;
    fn objc_msgSend_stret(receiver: *mut c_void, selector: *mut c_void, ...) -> *mut c_void;
    fn objc_msgSend_bool(receiver: *mut c_void, selector: *mut c_void, ...) -> bool;
    // Add dlsym for fetching global constants
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

// Helper to get a class pointer
unsafe fn get_class(name: &str) -> *mut c_void {
    unsafe {
        let cname = CString::new(name).unwrap();
        objc_getClass(cname.as_ptr())
    }
}

// Helper to get a selector pointer
pub unsafe fn get_sel(name: &str) -> *mut c_void {
    unsafe {
        let sname = CString::new(name).unwrap();
        sel_registerName(sname.as_ptr())
    }
}

// Helper to get a global symbol (like NSDefaultRunLoopMode)
unsafe fn get_global_symbol(name: &str) -> *mut c_void {
    unsafe {
        let c_name = CString::new(name).unwrap();
        // RTLD_DEFAULT is -2 on macOS
        let rtld_default = -2isize as *mut c_void;
        let symbol_addr = dlsym(rtld_default, c_name.as_ptr());
        if symbol_addr.is_null() {
            ptr::null_mut()
        } else {
            // The symbol is a pointer to the actual object (e.g., *mut NSString)
            // We need to dereference it to get the object
            *(symbol_addr as *mut *mut c_void)
        }
    }
}

/// Initialize and activate NSApplication
/// This must be called before creating any windows
pub unsafe fn initialize_ns_application() {
    unsafe {
        eprintln!("[macos.rs] Initializing NSApplication...");
        let ns_app_class = get_class("NSApplication");
        let shared_app_sel = get_sel("sharedApplication");
        let ns_app = objc_msgSend(ns_app_class, shared_app_sel);
        eprintln!(
            "[macos.rs] NSApplication sharedApplication obtained: {:?}",
            ns_app
        );

        // Set activation policy to regular app
        let set_activation_policy_sel = get_sel("setActivationPolicy:");
        let activation_policy: i64 = 0; // NSApplicationActivationPolicyRegular
        let _: *mut c_void = objc_msgSend(ns_app, set_activation_policy_sel, activation_policy);
        eprintln!("[macos.rs] Activation policy set");

        // Finish launching - required for terminal-launched apps to show windows
        let finish_launching_sel = get_sel("finishLaunching");
        let _: *mut c_void = objc_msgSend(ns_app, finish_launching_sel);
        eprintln!("[macos.rs] finishLaunching called");

        // Activate (bring to front)
        let activate_sel = get_sel("activateIgnoringOtherApps:");
        let _: *mut c_void = objc_msgSend(ns_app, activate_sel, 1u8 as std::os::raw::c_uint);
        eprintln!("[macos.rs] NSApplication activated");

        // Set the application to terminate when the last window closes
        // This makes the red X button actually quit the app
        let set_activation_policy_sel = get_sel("setActivationPolicy:");
        let activation_policy: i64 = 0; // NSApplicationActivationPolicyRegular
        let _: *mut c_void = objc_msgSend(ns_app, set_activation_policy_sel, activation_policy);

        // CRITICAL: Tell NSApp to terminate when last window closes
        // Without this, clicking the red X just hides the window
        // We need to use performSelector to call terminate: when window closes
        // Set a flag that makes closing the last window terminate the app
        // Unfortunately we can't set this directly, so we'll handle it in the event loop instead

        eprintln!("[macos.rs] Application configured to quit on window close");
    }
}

/// Create an NSWindow with the given title and size.
/// Returns a raw pointer to the NSWindow instance.
/// Create an NSWindow with the given title and size.
/// Returns a raw pointer to the NSWindow instance.
pub unsafe fn create_ns_window(title: &str, width: f32, height: f32) -> *mut c_void {
    unsafe {
        eprintln!(
            "[macos.rs] create_ns_window() called with title='{}', width={}, height={}",
            title, width, height
        );

        // Create autorelease pool
        let ns_autorelease_pool_class = get_class("NSAutoreleasePool");
        let pool: *mut c_void = objc_msgSend(ns_autorelease_pool_class, get_sel("alloc"));
        let pool: *mut c_void = objc_msgSend(pool, get_sel("init"));

        // NSApplication sharedApplication
        let ns_app_class = get_class("NSApplication");
        let shared_app_sel = get_sel("sharedApplication");
        let ns_app = objc_msgSend(ns_app_class, shared_app_sel);
        eprintln!("[macos.rs] Got NSApplication: {:?}", ns_app);

        // NSWindow alloc/initWithContentRect:styleMask:backing:defer:
        let ns_window_class = get_class("NSWindow");
        eprintln!("[macos.rs] Got NSWindow class: {:?}", ns_window_class);
        let alloc_sel = get_sel("alloc");
        let init_sel = get_sel("initWithContentRect:styleMask:backing:defer:");

        // Build NSRect struct (origin 0,0 size width,height)
        #[derive(repr(C)]
        struct NSRect {
            origin: NSPoint,
            size: NSSize,
        }
        #[derive(repr(C)]
        struct NSPoint {
            x: f64,
            y: f64,
        }
        #[derive(repr(C)]
        struct NSSize {
            width: f64,
            height: f64,
        }
        let rect = NSRect {
            origin: NSPoint { x: 0.0, y: 0.0 },
            size: NSSize {
                width: width as f64,
                height: height as f64,
            },
        };

        // Style mask: Titled | Closable | Resizable | Miniaturizable
        let style_mask: u64 = 1 << 0   // NSTitledWindowMask
            | 1 << 1   // NSClosableWindowMask
            | 1 << 3   // NSResizableWindowMask
            | 1 << 2; // NSMiniaturizableWindowMask
        // Backing store: Buffered
        let backing_store: u64 = 2; // NSBackingStoreBuffered

        let window_alloc = objc_msgSend(ns_window_class, alloc_sel);
        eprintln!("[macos.rs] NSWindow alloc: {:?}", window_alloc);

        // CRITICAL FIX: initWithContentRect expects NSRect by value, not by reference.
        // We must use a typed wrapper for objc_msgSend to pass the struct correctly on ARM64/x86_64.
        let init_msg: extern "C" fn(
            *mut c_void,
            *mut c_void,
            NSRect,
            u64,
            u64,
            bool,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());

        let ns_window = init_msg(
            window_alloc,
            init_sel,
            rect,
            style_mask,
            backing_store,
            false, // defer: NO
        );
        eprintln!("[macos.rs] NSWindow init complete: {:?}", ns_window);

        // Set window title using typed wrappers (now enabled)
        eprintln!("[macos.rs] Setting window title...");
        let set_title_sel = get_sel("setTitle:");
        let ns_string_class = get_class("NSString");

        if !ns_string_class.is_null() {
            let string_with_utf8_sel = get_sel("stringWithUTF8String:");
            let title_cstring = CString::new(title).unwrap();

            // Use a typed wrapper for NSString creation (returns *mut c_void)
            let ns_string_msg: extern "C" fn(
                *mut c_void,
                *mut c_void,
                *const c_char,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let title_nsstring: *mut c_void = ns_string_msg(
                ns_string_class,
                string_with_utf8_sel,
                title_cstring.as_ptr(),
            );

            if !title_nsstring.is_null() {
                // Typed wrapper for setTitle:
                let set_title_msg: extern "C" fn(
                    *mut c_void,
                    *mut c_void,
                    *mut c_void,
                ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
                let _: *mut c_void = set_title_msg(ns_window, set_title_sel, title_nsstring);
                eprintln!("[macos.rs] Title set successfully");
            }
        }

        // Center the window
        let center_sel = get_sel("center");
        let _: *mut c_void = objc_msgSend(ns_window, center_sel);
        eprintln!("[macos.rs] Window centered");

        // Set background color to dark gray to ensure visibility
        let ns_color_class = get_class("NSColor");
        eprintln!("[macos.rs] Got NSColor class: {:?}", ns_color_class);

        if !ns_color_class.is_null() {
            let dark_gray_sel = get_sel("darkGrayColor");
            let bg_color = objc_msgSend(ns_color_class, dark_gray_sel);
            eprintln!("[macos.rs] Got darkGrayColor: {:?}", bg_color);

            let set_bg_sel = get_sel("setBackgroundColor:");

            // Use typed wrapper for setBackgroundColor: to avoid ARM64 variadic issues
            let set_bg_msg: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let _: *mut c_void = set_bg_msg(ns_window, set_bg_sel, bg_color);
            eprintln!("[macos.rs] Background color set");
        } else {
            eprintln!("[macos.rs] ERROR: NSColor class is NULL");
        }

        // Make key and order front
        eprintln!("[macos.rs] Making window key and ordering front...");
        let make_key_and_order_front_sel = get_sel("makeKeyAndOrderFront:");
        let _: *mut c_void = objc_msgSend(
            ns_window,
            make_key_and_order_front_sel,
            ptr::null_mut::<c_void>(),
        );
        eprintln!("[macos.rs] Window is now key and front");

        // Make the window release when closed so we can detect window close
        let set_released_when_closed_sel = get_sel("setReleasedWhenClosed:");
        // Define the function type for setReleasedWhenClosed: which takes a BOOL (u8)
        type SetReleasedWhenClosedFn = extern "C" fn(*mut c_void, *mut c_void, u8);
        let set_released_when_closed: SetReleasedWhenClosedFn =
            std::mem::transmute(objc_msgSend as *const ());
        set_released_when_closed(ns_window, set_released_when_closed_sel, 1);
        eprintln!("[macos.rs] Window set to release when closed");

        // Set acceptsMouseMovedEvents: YES
        let set_accepts_mouse_moved_events_sel = get_sel("setAcceptsMouseMovedEvents:");
        type SetAcceptsMouseMovedEventsFn = extern "C" fn(*mut c_void, *mut c_void, u8);
        let set_accepts_mouse_moved_events: SetAcceptsMouseMovedEventsFn =
            std::mem::transmute(objc_msgSend as *const ());
        set_accepts_mouse_moved_events(ns_window, set_accepts_mouse_moved_events_sel, 1);
        eprintln!("[macos.rs] Window set to accept mouse moved events");

        // Force activate app again to bring to front
        let activate_sel = get_sel("activateIgnoringOtherApps:");
        let _: *mut c_void = objc_msgSend(ns_app, activate_sel, 1u8 as std::os::raw::c_uint);

        // Drain pool
        let _: *mut c_void = objc_msgSend(pool, get_sel("drain"));

        ns_window
    }
}

/// Run the NSApplication event loop. This blocks until the app terminates.
///
/// # Safety
/// - Must be called on the main thread
/// - NSApplication must be initialized via `initialize_ns_application` first
/// - The returned pointer must not be used after the app terminates
///
/// # DEPRECATED
/// This function is deprecated in favor of `poll_events` for non-blocking event handling.
#[derive(deprecated(note = "Use poll_events for non-blocking event loop")]
pub unsafe fn run_app_loop() {
    unsafe {
        let ns_app_class = get_class("NSApplication");
        let shared_app_sel = get_sel("sharedApplication");
        let ns_app = objc_msgSend(ns_app_class, shared_app_sel);
        let run_sel = get_sel("run");
        let _: *mut c_void = objc_msgSend(ns_app, run_sel);
    }
}

/// Poll for events in a non-blocking manner and invoke a callback for each event.
/// Returns `true` if the application should continue running, `false` if it should terminate.
///
/// # Safety
/// - Must be called on the main thread
/// - NSApplication must be initialized via `initialize_ns_application` first
/// - The callback must be valid for the duration of this call
///
/// # FFI Safety Invariants
/// - The callback is invoked synchronously within this function
/// - No Objective-C objects are retained beyond the scope of this function
/// - All NSEvent objects are autoreleased by the system
pub unsafe fn poll_events<F>(mut callback: F) -> bool
where
    F: FnMut(EventType) -> bool,
{
    unsafe {
        // Create an autorelease pool for this iteration
        let ns_autorelease_pool_class = get_class("NSAutoreleasePool");
        let pool: *mut c_void = objc_msgSend(ns_autorelease_pool_class, get_sel("alloc"));
        let pool: *mut c_void = objc_msgSend(pool, get_sel("init"));

        let ns_app_class = get_class("NSApplication");
        let shared_app_sel = get_sel("sharedApplication");
        let ns_app = objc_msgSend(ns_app_class, shared_app_sel);

        // Poll for next event with immediate timeout (non-blocking)
        let next_event_sel = get_sel("nextEventMatchingMask:untilDate:inMode:dequeue:");
        let distant_past_sel = get_sel("distantPast");
        let ns_date_class = get_class("NSDate");
        let distant_past: *mut c_void = objc_msgSend(ns_date_class, distant_past_sel);

        // NSEventMaskAny = NSUIntegerMax
        let event_mask: u64 = u64::MAX;

        // Use the canonical NSDefaultRunLoopMode symbol.
        let ns_default_run_loop_mode = get_global_symbol("NSDefaultRunLoopMode");

        if ns_default_run_loop_mode.is_null() {
            eprintln!("[macos.rs] CRITICAL ERROR: Failed to fetch NSDefaultRunLoopMode symbol!");
        }

        // eprintln!("[macos.rs] Polling events...");
        // eprintln!("[macos.rs] ns_app: {:?}", ns_app);
        // eprintln!("[macos.rs] ns_default_run_loop_mode: {:?}", ns_default_run_loop_mode);

        // nextEventMatchingMask needs a typed wrapper
        // Change bool to u8 for ABI safety (BOOL is signed char / bool, usually 1 byte)
        let next_event_msg: extern "C" fn(
            *mut c_void,
            *mut c_void,
            u64,
            *mut c_void,
            *mut c_void,
            u8,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());

        // eprintln!("[macos.rs] Polling for next event...");
        let mut event: *mut c_void = next_event_msg(
            ns_app,
            next_event_sel,
            event_mask,
            distant_past,
            ns_default_run_loop_mode,
            1, // dequeue: YES
        );
        // eprintln!("[macos.rs] Poll returned event: {:?}", event);

        // WORKAROUND: nextEventMatchingMask sometimes returns the mode string instead of nil.
        // Check if the returned pointer is actually an NSEvent using isKindOfClass:
        if !event.is_null() {
            let ns_event_class = get_class("NSEvent");
            let is_kind_of_class_sel = get_sel("isKindOfClass:");

            type IsKindOfClassFn = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> u8;
            let is_kind_of_class_msg: IsKindOfClassFn =
                std::mem::transmute(objc_msgSend as *const ());
            let is_event = is_kind_of_class_msg(event, is_kind_of_class_sel, ns_event_class);

            if is_event == 0 {
                // Not an NSEvent - likely the run loop mode string or some other object
                event = ptr::null_mut();
            }
        }

        let mut should_continue = true;

        if !event.is_null() {
            // Determine event type
            let event_type_sel = get_sel("type");
            let event_type_raw: u64 = std::mem::transmute(objc_msgSend(event, event_type_sel));

            let event_type = match event_type_raw {
                1 | 2 => {
                    // Get mouse location
                    let location_sel = get_sel("locationInWindow");
                    // NSPoint is 2 f64s, returned in registers on ARM64
                    type LocationFn = extern "C" fn(*mut c_void, *mut c_void) -> NSPoint;
                    let location_msg: LocationFn = std::mem::transmute(objc_msgSend as *const ());
                    let loc = location_msg(event, location_sel);

                    // In macOS, (0,0) is bottom-left. We might need to flip Y if the renderer expects top-left.
                    // But for now let's just pass raw window coordinates.

                    if event_type_raw == 1 {
                        EventType::LeftMouseDown(loc.x, loc.y)
                    } else {
                        EventType::LeftMouseUp(loc.x, loc.y)
                    }
                }
                10 => EventType::KeyDown,
                11 => EventType::KeyUp,
                _ => EventType::Other(event_type_raw),
            };

            // Check for Cmd+Q to quit the application (standard macOS shortcut)
            if event_type_raw == 10 {
                // KeyDown event - check if it's Cmd+Q
                let modifier_flags_sel = get_sel("modifierFlags");
                let modifier_flags: u64 =
                    std::mem::transmute(objc_msgSend(event, modifier_flags_sel));

                // NSEventModifierFlagCommand = 1 << 20 = 1048576
                let cmd_flag = 1u64 << 20;
                let has_cmd = (modifier_flags & cmd_flag) != 0;

                if has_cmd {
                    // Get the key character
                    let characters_sel = get_sel("characters");
                    let characters: *mut c_void = objc_msgSend(event, characters_sel);

                    if !characters.is_null() {
                        // Get the first character from the NSString
                        // characterAtIndex: returns unichar (u16), not a pointer
                        let char_at_sel = get_sel("characterAtIndex:");
                        type CharAtIndexFn = extern "C" fn(*mut c_void, *mut c_void, usize) -> u16;
                        let char_at_msg: CharAtIndexFn =
                            std::mem::transmute(objc_msgSend as *const ());
                        let first_char: u16 = char_at_msg(characters, char_at_sel, 0);
                        // Check if it's 'q' or 'Q'
                        if first_char == b'q' as u16 || first_char == b'Q' as u16 {
                            eprintln!("[macos.rs] Cmd+Q detected, quitting application");
                            should_continue = false;
                        }
                    }
                }
            }

            // Invoke callback
            if should_continue {
                should_continue = callback(event_type);
            }

            // Only send specific safe events to the application to prevent crashes
            // We've observed crashes with NSMouseEntered (8) and NSMouseMoved (5)
            // and even standard mouse clicks (1, 2) in this specific environment.
            // We allow keyboard events (10, 11, 12) for shortcuts like Cmd+Q.
            let send_event_sel = get_sel("sendEvent:");
            let is_safe_event = event_type_raw == 10 || // KeyDown
                event_type_raw == 11 || // KeyUp
                event_type_raw == 12; // FlagsChanged

            if is_safe_event {
                // eprintln!("[macos.rs] Sending event type {} to NSApp", event_type);
                let _: *mut c_void = objc_msgSend(ns_app, send_event_sel, event);
            } else {
                // eprintln!("[macos.rs] Skipping unsafe event type {}", event_type);
            }
        }

        // Check if all windows have been closed (user clicked the close button)
        // This is how we detect window close on macOS since the close button
        // doesn't generate a regular event
        let windows_sel = get_sel("windows");
        let windows: *mut c_void = objc_msgSend(ns_app, windows_sel);
        if !windows.is_null() {
            let count_sel = get_sel("count");
            let window_count: usize = std::mem::transmute(objc_msgSend(windows, count_sel));

            // If no windows left, quit the app
            if window_count == 0 {
                should_continue = false;
            }
        }

        // Always update windows, even if there are no events
        // This is necessary for proper window display on macOS
        // UPDATE: updateWindows is deprecated and might be causing exceptions.
        // Removing it to see if it fixes the "foreign exception" crash.
        // let update_windows_sel = get_sel("updateWindows");
        // let _: *mut c_void = objc_msgSend(ns_app, update_windows_sel);

        // Drain the pool
        let _: *mut c_void = objc_msgSend(pool, get_sel("drain"));

        should_continue
    }
}

/// Helper to create an NSString from a Rust string
///
/// # Safety
/// - Returned NSString is autoreleased and must be used immediately
/// - Caller must ensure an autorelease pool is active
unsafe fn get_ns_string(s: &str) -> *mut c_void {
    unsafe {
        let ns_string_class = get_class("NSString");
        let string_with_utf8_sel = get_sel("stringWithUTF8String:");
        let c_str = CString::new(s).unwrap();
        let ns_string_msg: extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        ns_string_msg(ns_string_class, string_with_utf8_sel, c_str.as_ptr())
    }
}

/// Point structure for macOS coordinates
#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

/// Event types that can be received from the macOS event system
#[derive(Debug, Clone, Copy)]
pub enum EventType {
    LeftMouseDown(f64, f64),
    LeftMouseUp(f64, f64),
    KeyDown,
    KeyUp,
    Other(u64),
}

/// Create and attach a CAMetalLayer to an NSWindow for Metal rendering.
/// Returns a raw pointer to the CAMetalLayer instance.
pub unsafe fn create_metal_layer(ns_window: *mut c_void) -> *mut c_void {
    unsafe {
        eprintln!(
            "[macos.rs] create_metal_layer() called with window: {:?}",
            ns_window
        );

        // CRITICAL: Create NSAutoreleasePool for proper Objective-C memory management
        eprintln!("[macos.rs]Creating NSAutoreleasePool...");
        let ns_autorelease_pool_class = get_class("NSAutoreleasePool");
        let pool: *mut c_void = objc_msgSend(ns_autorelease_pool_class, get_sel("alloc"));
        let pool: *mut c_void = objc_msgSend(pool, get_sel("init"));
        eprintln!("[macos.rs] NSAutoreleasePool created: {:?}", pool);

        // Get the content view of the window
        eprintln!("[macos.rs] Getting contentView...");
        let content_view_sel = get_sel("contentView");
        let content_view: *mut c_void = objc_msgSend(ns_window, content_view_sel);
        eprintln!("[macos.rs] Got contentView: {:?}", content_view);

        // Create CAMetalLayer with validation
        eprintln!("[macos.rs] Getting CAMetalLayer class...");
        let ca_metal_layer_class = get_class("CAMetalLayer");

        if ca_metal_layer_class.is_null() {
            eprintln!(
                "[macos.rs] ERROR: CAMetalLayer class not found, Metal framework may not be available"
            );
            return ptr::null_mut();
        }
        eprintln!(
            "[macos.rs] Got CAMetalLayer class: {:?}",
            ca_metal_layer_class
        );

        eprintln!("[macos.rs] Allocating CAMetalLayer...");
        let layer_alloc: *mut c_void = objc_msgSend(ca_metal_layer_class, get_sel("alloc"));
        eprintln!("[macos.rs] CAMetalLayer allocated: {:?}", layer_alloc);

        if layer_alloc.is_null() {
            eprintln!("[macos.rs] ERROR: Failed to allocate CAMetalLayer");
            return ptr::null_mut();
        }

        eprintln!("[macos.rs] Initializing CAMetalLayer...");
        let layer: *mut c_void = objc_msgSend(layer_alloc, get_sel("init"));
        eprintln!("[macos.rs] CAMetalLayer initialized: {:?}", layer);

        if layer.is_null() {
            eprintln!("[macos.rs] ERROR: Failed to initialize CAMetalLayer");
            return ptr::null_mut();
        }

        // Set the layer's pixel format (BGRA8Unorm is standard) - Fixed implementation
        // Use platform-safe approach to avoid crashes on ARM64 and Intel Macs
        if !layer.is_null() {
            eprintln!("[macos.rs] Setting pixel format on CAMetalLayer...");

            // First, validate the layer responds to setPixelFormat:
            let set_pixel_format_sel = get_sel("setPixelFormat:");
            let respondsToSelector_sel = get_sel("respondsToSelector:");

            {
                // Check if layer responds to setPixelFormat: selector
                let msg_responds: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool =
                    std::mem::transmute(objc_msgSend as *const ());
                let responds = msg_responds(layer, respondsToSelector_sel, set_pixel_format_sel);

                if responds {
                    eprintln!("[macos.rs] Layer responds to setPixelFormat:, proceeding...");

                    // Use safe calling convention for setPixelFormat:
                    let pixel_format: u64 = 80; // MTLPixelFormatBGRA8Unorm

                    // Platform-specific message sending for safety
                    #[cfg(target_arch = "x86_64")]
                    {
                        let set_pixel_format_msg: extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            u64,
                        )
                            -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
                        let _: *mut c_void =
                            set_pixel_format_msg(layer, set_pixel_format_sel, pixel_format);
                    }

                    #[cfg(target_arch = "aarch64")]
                    {
                        // ARM64 requires different calling convention for variadic functions
                        let set_pixel_format_msg: extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            u64,
                        )
                            -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
                        let _: *mut c_void =
                            set_pixel_format_msg(layer, set_pixel_format_sel, pixel_format);
                    }

                    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
                    {
                        // Fallback for other architectures
                        let _: *mut c_void =
                            objc_msgSend(layer, set_pixel_format_sel, pixel_format);
                    }

                    eprintln!("[macos.rs] Pixel format set successfully");
                } else {
                    eprintln!("[macos.rs] Layer does not respond to setPixelFormat:, skipping");
                }
            }
        } else {
            eprintln!("[macos.rs] Layer is null, cannot set pixel format");
        }

        // Enable the view to use a layer with validation
        eprintln!("[macos.rs] Setting wantsLayer...");
        let set_wants_layer_sel = get_sel("setWantsLayer:");

        // Check if content view responds to setWantsLayer:
        let respondsToSelector_sel = get_sel("respondsToSelector:");
        {
            let msg_responds: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool =
                std::mem::transmute(objc_msgSend as *const ());
            let responds = msg_responds(content_view, respondsToSelector_sel, set_wants_layer_sel);

            if responds {
                // Use a typed wrapper for objc_msgSend to avoid variadic issues on ARM64
                {
                    let msg_send_bool: extern "C" fn(*mut c_void, *mut c_void, i32) -> *mut c_void =
                        std::mem::transmute(objc_msgSend as *const ());
                    let _: *mut c_void = msg_send_bool(content_view, set_wants_layer_sel, 1); // YES
                }
                eprintln!("[macos.rs] wantsLayer set successfully");
            } else {
                eprintln!("[macos.rs] WARNING: contentView does not respond to setWantsLayer:");
            }
        }

        // Retain the layer before setting it on the content view to ensure it stays alive during the call
        eprintln!("[macos.rs] Retaining layer before setting on content view...");
        let _: *mut c_void = objc_msgSend(layer, get_sel("retain"));
        eprintln!("[macos.rs] Layer retained");

        // Set the layer on the content view using a typed wrapper with validation
        eprintln!("[macos.rs] Setting layer on content view...");
        let set_layer_sel = get_sel("setLayer:");

        // Check if content view responds to setLayer:
        let respondsToSelector_sel = get_sel("respondsToSelector:");
        {
            let msg_responds: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool =
                std::mem::transmute(objc_msgSend as *const ());
            let responds = msg_responds(content_view, respondsToSelector_sel, set_layer_sel);

            if responds && !layer.is_null() {
                // Set the layer on the content view using a typed wrapper
                {
                    let msg_send_ptr: extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                    ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
                    let _: *mut c_void = msg_send_ptr(content_view, set_layer_sel, layer);
                }
                eprintln!("[macos.rs] Layer set on content view successfully");
            } else {
                if !responds {
                    eprintln!("[macos.rs] WARNING: contentView does not respond to setLayer:");
                }
                if layer.is_null() {
                    eprintln!("[macos.rs] ERROR: Cannot set null layer on content view");
                }
            }
        }

        // Drain the autorelease pool
        eprintln!("[macos.rs] Draining NSAutoreleasePool...");
        let _: *mut c_void = objc_msgSend(pool, get_sel("drain"));
        eprintln!("[macos.rs] NSAutoreleasePool drained");

        eprintln!(
            "[macos.rs] create_metal_layer() returning layer: {:?}",
            layer
        );
        layer
    }
}

/// Create an NSString from a Rust string
pub unsafe fn create_ns_string(s: &str) -> *mut c_void {
    unsafe {
        let nsstring_class = get_class("NSString");
        let alloc_sel = get_sel("alloc");
        let init_with_utf8_sel = get_sel("initWithUTF8String:");
        let nsstring_ptr = objc_msgSend(nsstring_class, alloc_sel);
        let cstr = std::ffi::CString::new(s).unwrap();
        let result = objc_msgSend(nsstring_ptr, init_with_utf8_sel, cstr.as_ptr());
        result
    }
}

/// Release an NSObject
pub unsafe fn release_ns_object(obj: *mut c_void) {
    unsafe {
        let release_sel = get_sel("release");
        let _: *mut c_void = objc_msgSend(obj, release_sel);
    }
}

/// Set the title of an NSWindow
pub unsafe fn ns_window_set_title(window: *mut c_void, title: *mut c_void) {
    unsafe {
        let set_title_sel = get_sel("setTitle:");
        let _: *mut c_void = objc_msgSend(window, set_title_sel, title);
    }
}

/// Close an NSWindow
pub unsafe fn ns_window_close(window: *mut c_void) {
    unsafe {
        let close_sel = get_sel("close");
        let _: *mut c_void = objc_msgSend(window, close_sel);
    }
}

/// Create a Metal command buffer
pub unsafe fn metal_command_buffer_create() -> *mut c_void {
    unsafe {
        let device = metal_get_default_device();
        if device.is_null() {
            return ptr::null_mut();
        }
        let new_command_buffer_sel = get_sel("newCommandBuffer");
        let command_buffer = objc_msgSend(device, new_command_buffer_sel);
        command_buffer
    }
}

/// Get the next drawable from a CAMetalLayer
pub unsafe fn metal_layer_next_drawable(layer: *mut c_void) -> *mut c_void {
    unsafe {
        let next_drawable_sel = get_sel("nextDrawable");
        let drawable = objc_msgSend(layer, next_drawable_sel);
        drawable
    }
}

/// Get the texture from a drawable
pub unsafe fn metal_drawable_texture(drawable: *mut c_void) -> *mut c_void {
    unsafe {
        let texture_sel = get_sel("texture");
        let texture = objc_msgSend(drawable, texture_sel);
        texture
    }
}

/// Blit texture using command buffer
pub unsafe fn metal_command_buffer_blit_texture(
    command_buffer: *mut c_void,
    source_texture: *mut c_void,
    dest_texture: *mut c_void,
    source_slice: u32,
    source_level: u32,
    dest_slice: u32,
    dest_level: u32,
    source_origin: [u32; 3],
    dest_origin: [u32; 3],
    size: [u32; 3],
) {
    unsafe {
        let blit_command_encoder_sel = get_sel("blitCommandEncoder");
        let encoder = objc_msgSend(command_buffer, blit_command_encoder_sel);

        let copy_sel = get_sel(
            "copyFromSourceTexture:sourceSlice:sourceLevel:toDestination:destinationSlice:destinationLevel:sourceOrigin:destinationOrigin:sourceSize:",
        );

        let origin_sel = get_sel("origin");
        let size_sel = get_sel("size");

        let MTLOrigin = objc_getClass(b"MTLOrigin\0".as_ptr() as *const c_char);
        let MTLSize = objc_getClass(b"MTLSize\0".as_ptr() as *const c_char);

        let origin_init_sel = get_sel("initWithX:y:z:");
        let size_init_sel = get_sel("initWithWidth:height:depth:");

        let source_origin_ptr = objc_msgSend(
            MTLOrigin,
            origin_init_sel,
            source_origin[0],
            source_origin[1],
            source_origin[2],
        );
        let dest_origin_ptr = objc_msgSend(
            MTLOrigin,
            origin_init_sel,
            dest_origin[0],
            dest_origin[1],
            dest_origin[2],
        );
        let size_ptr = objc_msgSend(MTLSize, size_init_sel, size[0], size[1], size[2]);

        let _: *mut c_void = objc_msgSend(
            encoder,
            copy_sel,
            source_texture,
            source_slice,
            source_level,
            dest_texture,
            dest_slice,
            dest_level,
            source_origin_ptr,
            dest_origin_ptr,
            size_ptr,
        );

        let end_encoding_sel = get_sel("endEncoding");
        let _: *mut c_void = objc_msgSend(encoder, end_encoding_sel);
    }
}

/// Present drawable using command buffer
pub unsafe fn metal_command_buffer_present_drawable(
    command_buffer: *mut c_void,
    drawable: *mut c_void,
) {
    unsafe {
        let present_drawable_sel = get_sel("presentDrawable:");
        let _: *mut c_void = objc_msgSend(command_buffer, present_drawable_sel, drawable);
    }
}

/// Commit a Metal command buffer
pub unsafe fn metal_command_buffer_commit(command_buffer: *mut c_void) {
    unsafe {
        let commit_sel = get_sel("commit");
        let _: *mut c_void = objc_msgSend(command_buffer, commit_sel);
    }
}
