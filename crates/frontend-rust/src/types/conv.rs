//! Callable conventions: the ABI a signature selects.

use crate::configuration::Platform;

/// A signature's calling convention: Rust's, or one of the C family, each
/// also with a variadic tail after its fixed parameters (only a foreign
/// declaration or a pointer type has one). `"C-unwind"`, `"sysv64"`,
/// `"system"` and `"cdecl"` and their unwinding forms are distinct type
/// identities that lower as C's on Linux: panics abort. `"win64"` is a
/// type as well, whose functions the backend has no convention for, and
/// on x86-64 so is `"efiapi"` ([`Conv::is_microsoft`]). The discriminant
/// is the metadata byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Conv {
    #[default]
    Rust,
    C,
    CVariadic,
    CUnwind,
    CUnwindVariadic,
    Sysv64,
    Sysv64Variadic,
    Sysv64Unwind,
    Sysv64UnwindVariadic,
    /// `extern "rust-call"`: a source core's callable members and
    /// pointers, lowered as Rust's; its own type identity.
    RustCall,
    System,
    SystemUnwind,
    Cdecl,
    CdeclVariadic,
    CdeclUnwind,
    CdeclUnwindVariadic,
    Win64,
    Win64Unwind,
    Efiapi,
}

impl Conv {
    /// Every convention, by metadata byte.
    pub const ALL: [Conv; 19] = [
        Conv::Rust,
        Conv::C,
        Conv::CVariadic,
        Conv::CUnwind,
        Conv::CUnwindVariadic,
        Conv::Sysv64,
        Conv::Sysv64Variadic,
        Conv::Sysv64Unwind,
        Conv::Sysv64UnwindVariadic,
        Conv::RustCall,
        Conv::System,
        Conv::SystemUnwind,
        Conv::Cdecl,
        Conv::CdeclVariadic,
        Conv::CdeclUnwind,
        Conv::CdeclUnwindVariadic,
        Conv::Win64,
        Conv::Win64Unwind,
        Conv::Efiapi,
    ];

    /// Whether this is of the C family (lowered by C's convention),
    /// variadic, unwinding or not.
    pub fn is_c(self) -> bool {
        !self.is_rust()
    }

    /// Rust's convention, `"rust-call"` included.
    pub fn is_rust(self) -> bool {
        matches!(self, Conv::Rust | Conv::RustCall)
    }

    pub fn is_variadic(self) -> bool {
        matches!(
            self,
            Conv::CVariadic
                | Conv::CUnwindVariadic
                | Conv::Sysv64Variadic
                | Conv::Sysv64UnwindVariadic
                | Conv::CdeclVariadic
                | Conv::CdeclUnwindVariadic
        )
    }

    /// Whether functions of this convention pass their arguments as
    /// Microsoft's x64 convention does.
    pub fn is_microsoft(self, platform: Platform) -> bool {
        platform == Platform::X86_64Linux
            && matches!(self, Conv::Win64 | Conv::Win64Unwind | Conv::Efiapi)
    }

    /// Whether `platform` has this convention: those named after x86-64
    /// are only there.
    pub fn is_of(self, platform: Platform) -> bool {
        platform == Platform::X86_64Linux
            || !matches!(
                self,
                Conv::Sysv64
                    | Conv::Sysv64Variadic
                    | Conv::Sysv64Unwind
                    | Conv::Sysv64UnwindVariadic
                    | Conv::Win64
                    | Conv::Win64Unwind
            )
    }

    /// Whether an unwind may cross this C-family convention (rustc's
    /// `fn_can_unwind` over `C { unwind }`).
    pub fn unwinds(self) -> bool {
        matches!(
            self,
            Conv::CUnwind
                | Conv::CUnwindVariadic
                | Conv::Sysv64Unwind
                | Conv::Sysv64UnwindVariadic
                | Conv::SystemUnwind
                | Conv::CdeclUnwind
                | Conv::CdeclUnwindVariadic
                | Conv::Win64Unwind
        )
    }

    /// This convention with a variadic tail, which C's own forms take
    /// (rustc's `supports_c_variadic`).
    pub fn variadic(self) -> Option<Conv> {
        match self {
            Conv::Rust
            | Conv::RustCall
            | Conv::System
            | Conv::SystemUnwind
            | Conv::Win64
            | Conv::Win64Unwind
            | Conv::Efiapi => None,
            Conv::C | Conv::CVariadic => Some(Conv::CVariadic),
            Conv::CUnwind | Conv::CUnwindVariadic => Some(Conv::CUnwindVariadic),
            Conv::Sysv64 | Conv::Sysv64Variadic => Some(Conv::Sysv64Variadic),
            Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => Some(Conv::Sysv64UnwindVariadic),
            Conv::Cdecl | Conv::CdeclVariadic => Some(Conv::CdeclVariadic),
            Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => Some(Conv::CdeclUnwindVariadic),
        }
    }

    /// The fixed convention an ABI string names in the C family.
    pub fn of_c_family(abi: &str) -> Option<Conv> {
        match abi {
            "C" => Some(Conv::C),
            "C-unwind" => Some(Conv::CUnwind),
            "sysv64" => Some(Conv::Sysv64),
            "sysv64-unwind" => Some(Conv::Sysv64Unwind),
            "system" => Some(Conv::System),
            "system-unwind" => Some(Conv::SystemUnwind),
            "cdecl" => Some(Conv::Cdecl),
            "cdecl-unwind" => Some(Conv::CdeclUnwind),
            "win64" => Some(Conv::Win64),
            "win64-unwind" => Some(Conv::Win64Unwind),
            "efiapi" => Some(Conv::Efiapi),
            _ => None,
        }
    }

    /// The types view's name of a convention other than Rust's (the
    /// reference's).
    pub fn name(self) -> &'static str {
        match self {
            Conv::CUnwind | Conv::CUnwindVariadic => "CUnwind",
            Conv::Sysv64 | Conv::Sysv64Variadic => "Sysv64",
            Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => "Sysv64Unwind",
            Conv::RustCall => "RustCall",
            Conv::System => "System",
            Conv::SystemUnwind => "SystemUnwind",
            Conv::Cdecl | Conv::CdeclVariadic => "Cdecl",
            Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => "CdeclUnwind",
            Conv::Win64 => "Win64",
            Conv::Win64Unwind => "Win64Unwind",
            Conv::Efiapi => "EfiApi",
            _ => "C",
        }
    }

    /// C's (fixed) convention when `c`, else Rust's.
    pub fn of(c: bool) -> Conv {
        if c { Conv::C } else { Conv::Rust }
    }
}
