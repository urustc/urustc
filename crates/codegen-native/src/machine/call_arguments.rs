//! Translation of dev/src/machine/call_arguments.h.
use super::lowir_instruction_h::kNoId;
pub use super::machine_call_arguments_cpp::{
    apply_argument_types, argument_shape, call_argument_types,
};
use crate::compat::{BadAlloc, owned::Owned, vector};

// Rust must distinguish Layout scratch's default initialization from new
// Layout() value initialization. Implemented by each target layout record.
pub trait CallPlanLayout: Default {
    fn value_initialized() -> Self;
}

#[repr(C)]
#[derive(Default)]
pub struct CallPlanCache<Layout: CallPlanLayout> {
    pub entry: Vec<u32>,
    pub layouts: Vec<Owned<Layout>>,
    pub used: u32,
    pub scratch: Layout,
}
impl<Layout: CallPlanLayout> CallPlanCache<Layout> {
    pub fn reset(&mut self, instructions: usize) -> Result<(), BadAlloc> {
        vector::assign(&mut self.entry, instructions, kNoId)?;
        self.used = 0;
        Ok(())
    }
    pub fn known(&self, inst: u32) -> *const Layout {
        if self.entry[inst as usize] != kNoId {
            self.layouts[self.entry[inst as usize] as usize].as_ptr()
        } else {
            std::ptr::null()
        }
    }
    pub fn known_index(&self, inst: u32) -> Option<u32> {
        let index = self.entry[inst as usize];
        (index != kNoId).then_some(index)
    }

    pub fn at(&self, index: u32) -> &Layout {
        self.layouts[index as usize].get()
    }

    pub fn at_mut(&mut self, index: u32) -> &mut Layout {
        self.layouts[index as usize].get_mut()
    }

    // Raw identity lets the cache retain the C++ alias across later demands.
    // Dereferencing consumers must end conflicting borrows before each access;
    // the independently allocated pointee lives until cache destruction.
    pub fn add(&mut self, inst: u32) -> Result<*mut Layout, BadAlloc> {
        let index = self.add_index(inst)?;
        Ok(self.layouts[index as usize].as_ptr())
    }

    #[inline(always)]
    pub fn add_index(&mut self, inst: u32) -> Result<u32, BadAlloc> {
        if self.used as usize == self.layouts.len() {
            // new CallLayout() value-initializes the otherwise uninitialized
            // result_part array before applying its member initializers.
            let layout = Owned::try_new_with(|| -> Result<_, BadAlloc> {
                let layout = Layout::value_initialized();
                Ok(layout)
            })?;
            // C++ passes a raw new pointer to emplace_back: a vector growth
            // failure occurs before unique_ptr takes ownership, leaking it.
            let layout = std::mem::ManuallyDrop::new(layout);
            vector::reserve_one(&mut self.layouts)?;
            self.layouts
                .push(std::mem::ManuallyDrop::into_inner(layout));
        }
        self.entry[inst as usize] = self.used;
        let index = self.used;
        self.used = self.used.wrapping_add(1);
        Ok(index)
    }
}
impl<Layout: CallPlanLayout> Drop for CallPlanCache<Layout> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.scratch));
        drop(std::mem::take(&mut self.layouts));
        drop(std::mem::take(&mut self.entry));
    }
}
