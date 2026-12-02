use alloc::{string::String, vec, vec::Vec};
use asr::{signature::Signature, Address, Process};

/// Signature matching `SceneTree::SceneTree()` singleton store in MONOMOON.exe (Godot 4.6.0 x64).
/// `cmp qword ptr [rip+disp32], rbx; jne +7; mov qword ptr [rip+disp32], r14`
const SCENE_TREE_SINGLETON_SIG: Signature<16> =
    Signature::new("48 39 1d ?? ?? ?? ?? 75 07 4c 89 35 ?? ?? ?? ??");

mod offsets {
    pub mod scene_tree {
        pub const ROOT: u64 = 0x328;
        pub const CURRENT_FRAME: u64 = 0x780;
        pub const CURRENT_SCENE: u64 = 0x830;
    }

    pub mod node {
        pub const CHILDREN_HASHMAP_HEAD: u64 = 0x160;
        pub const NAME: u64 = 0x1d8;
    }

    pub mod hash_map_elem {
        pub const NEXT: u64 = 0x00;
        pub const KEY: u64 = 0x10;
        pub const VALUE: u64 = 0x18;
    }

    pub mod object {
        pub const SCRIPT_INSTANCE: u64 = 0x60;
    }

    pub mod gdscript_instance {
        pub const SCRIPT: u64 = 0x18;
        pub const MEMBERS_COWDATA_PTR: u64 = 0x28;
    }

    pub mod gdscript {
        pub const MEMBER_INDICES_HEAD: u64 = 0x1c8;
    }

    pub mod string_name_data {
        pub const NAME_COWDATA_PTR: u64 = 0x08;
    }

    pub mod array_private {
        pub const ARRAY_COWDATA_PTR: u64 = 0x10;
    }

    pub mod variant {
        pub const STRIDE: u64 = 0x18;
        pub const OBJ_PTR: u64 = 0x10;
    }

    pub mod canvas_item {
        pub const VISIBLE: u64 = 0x390;
    }
}

pub mod variant_type {
    pub const NIL: u32 = 0;
    pub const BOOL: u32 = 1;
    pub const INT: u32 = 2;
    pub const OBJECT: u32 = 24;
    pub const ARRAY: u32 = 28;
}

const MAX_STRING_NAME_CHARS: usize = 256;
const MAX_HASHMAP_STEPS: usize = 512;
const MAX_ARRAY_LEN: usize = 4096;
const VARIANT_CHUNK_CAP: usize = 64;

#[derive(Copy, Clone, Debug)]
pub struct SceneTree(pub Address);

impl SceneTree {
    /// Locate the live `SceneTree` singleton in `MONOMOON.exe`.
    pub fn locate(process: &Process) -> Option<Self> {
        let (base, size) = process
            .get_module_range("MONOMOON.exe")
            .or_else(|_| process.get_main_module_range())
            .ok()?;

        let match_addr = SCENE_TREE_SINGLETON_SIG
            .scan_process_range(process, (base, size))?;

        let disp = process.read::<i32>(match_addr + 3).ok()? as i64;
        let slot_addr =
            Address::new((match_addr.value() as i64).wrapping_add(7).wrapping_add(disp) as u64);
        let ptr = process.read::<u64>(slot_addr).ok()?;
        if ptr == 0 {
            return None;
        }
        Some(Self(Address::new(ptr)))
    }

    /// Read the root `Window` node pointer (`SceneTree.root`).
    pub fn root(self, process: &Process) -> Option<Address> {
        let ptr = process.read::<u64>(self.0 + offsets::scene_tree::ROOT).ok()?;
        (ptr != 0).then(|| Address::new(ptr))
    }

    /// Read `SceneTree.get_frame()`.
    #[allow(dead_code)]
    pub fn current_frame(self, process: &Process) -> Option<i64> {
        process
            .read::<i64>(self.0 + offsets::scene_tree::CURRENT_FRAME)
            .ok()
    }

    /// Read `SceneTree.current_scene`.
    #[allow(dead_code)]
    pub fn current_scene(self, process: &Process) -> Option<Address> {
        let ptr = process
            .read::<u64>(self.0 + offsets::scene_tree::CURRENT_SCENE)
            .ok()?;
        (ptr != 0).then(|| Address::new(ptr))
    }
}

/// Read a Godot 4.6 `StringName::_Data*` into a UTF-8 `String`.
pub fn read_string_name(process: &Process, sn_data_ptr: u64) -> Option<String> {
    if sn_data_ptr == 0 {
        return None;
    }
    let cow_ptr = process
        .read::<u64>(Address::new(sn_data_ptr) + offsets::string_name_data::NAME_COWDATA_PTR)
        .ok()?;
    if cow_ptr == 0 {
        return Some(String::new());
    }

    let raw_len = process
        .read::<u64>(Address::new(cow_ptr.checked_sub(8)?))
        .ok()?;
    let char_len = raw_len.saturating_sub(1) as usize;
    if char_len == 0 {
        return Some(String::new());
    }
    if char_len > MAX_STRING_NAME_CHARS {
        return None;
    }

    let mut buf = [0u32; MAX_STRING_NAME_CHARS];
    process
        .read_into_slice(Address::new(cow_ptr), &mut buf[..char_len])
        .ok()?;

    let mut out = String::with_capacity(char_len);
    for &cp in &buf[..char_len] {
        if let Some(ch) = char::from_u32(cp) {
            out.push(ch);
        }
    }
    Some(out)
}

/// Read `Node.name` from a `Node*`.
#[allow(dead_code)]
pub fn read_node_name(process: &Process, node: Address) -> Option<String> {
    let sn_data = process.read::<u64>(node + offsets::node::NAME).ok()?;
    read_string_name(process, sn_data)
}

/// Read `CanvasItem::visible` from a `CanvasItem*` (`Node2D` / `Control`).
pub fn read_canvas_item_visible(process: &Process, canvas_item: Address) -> Option<bool> {
    let v = process
        .read::<u8>(canvas_item + offsets::canvas_item::VISIBLE)
        .ok()?;
    Some(v != 0)
}

/// Find an immediate child node by name in `Node::data.children` (`HashMap<StringName, Node*>`).
pub fn find_child_node(process: &Process, parent_node: Address, target_name: &str) -> Option<Address> {
    let mut elem = process
        .read::<u64>(parent_node + offsets::node::CHILDREN_HASHMAP_HEAD)
        .ok()?;

    for _ in 0..MAX_HASHMAP_STEPS {
        if elem == 0 {
            break;
        }
        let elem_addr = Address::new(elem);
        let key = process
            .read::<u64>(elem_addr + offsets::hash_map_elem::KEY)
            .ok()?;
        if let Some(name) = read_string_name(process, key) {
            if name == target_name {
                let child_ptr = process
                    .read::<u64>(elem_addr + offsets::hash_map_elem::VALUE)
                    .ok()?;
                return (child_ptr != 0).then(|| Address::new(child_ptr));
            }
        }
        elem = process
            .read::<u64>(elem_addr + offsets::hash_map_elem::NEXT)
            .ok()?;
    }
    None
}

/// Read `Object::script_instance` (`GDScriptInstance*`).
pub fn get_script_instance(process: &Process, object: Address) -> Option<Address> {
    let ptr = process
        .read::<u64>(object + offsets::object::SCRIPT_INSTANCE)
        .ok()?;
    (ptr != 0).then(|| Address::new(ptr))
}

/// Resolve member slot indices from `GDScript::member_indices` for a list of property names.
pub fn resolve_member_indices(
    process: &Process,
    script_instance: Address,
    names: &[&str],
) -> Vec<Option<usize>> {
    let mut result = vec![None; names.len()];
    let Ok(script_ptr) = process.read::<u64>(script_instance + offsets::gdscript_instance::SCRIPT)
    else {
        return result;
    };
    if script_ptr == 0 {
        return result;
    }

    let Ok(mut elem) =
        process.read::<u64>(Address::new(script_ptr) + offsets::gdscript::MEMBER_INDICES_HEAD)
    else {
        return result;
    };

    let mut remaining = names.len();
    for _ in 0..MAX_HASHMAP_STEPS {
        if elem == 0 || remaining == 0 {
            break;
        }
        let elem_addr = Address::new(elem);
        let Ok(key) = process.read::<u64>(elem_addr + offsets::hash_map_elem::KEY) else {
            break;
        };
        if let Some(member_name) = read_string_name(process, key) {
            if let Ok(index) = process.read::<i32>(elem_addr + offsets::hash_map_elem::VALUE) {
                if index >= 0 {
                    for (slot, &wanted) in names.iter().enumerate() {
                        if result[slot].is_none() && member_name == wanted {
                            result[slot] = Some(index as usize);
                            remaining -= 1;
                        }
                    }
                }
            }
        }
        let Ok(next) = process.read::<u64>(elem_addr + offsets::hash_map_elem::NEXT) else {
            break;
        };
        elem = next;
    }

    result
}

/// Locate the memory address of a `Variant` member by slot index on a `GDScriptInstance`.
pub fn read_member_variant_addr(
    process: &Process,
    script_instance: Address,
    index: usize,
) -> Option<Address> {
    let cow_ptr = process
        .read::<u64>(script_instance + offsets::gdscript_instance::MEMBERS_COWDATA_PTR)
        .ok()?;
    if cow_ptr == 0 {
        return None;
    }
    let len = process
        .read::<u64>(Address::new(cow_ptr.checked_sub(8)?))
        .ok()?;
    if (index as u64) >= len {
        return None;
    }
    Some(Address::new(cow_ptr + (index as u64) * offsets::variant::STRIDE))
}

/// Read a `Variant::BOOL` value.
pub fn read_variant_bool(process: &Process, variant_addr: Address) -> Option<bool> {
    let mut buf = [0u8; 16];
    process.read_into_buf(variant_addr, &mut buf).ok()?;
    let ty = u32::from_le_bytes(buf[0..4].try_into().ok()?);
    if ty != variant_type::BOOL {
        return None;
    }
    Some(buf[8] != 0)
}

/// Read a `Variant::INT` value.
pub fn read_variant_int(process: &Process, variant_addr: Address) -> Option<i64> {
    let mut buf = [0u8; 16];
    process.read_into_buf(variant_addr, &mut buf).ok()?;
    let ty = u32::from_le_bytes(buf[0..4].try_into().ok()?);
    if ty != variant_type::INT {
        return None;
    }
    Some(i64::from_le_bytes(buf[8..16].try_into().ok()?))
}

/// Read a `Variant::OBJECT` value (`Some(None)` if `NIL` or null object).
pub fn read_variant_object(process: &Process, variant_addr: Address) -> Option<Option<Address>> {
    let mut buf = [0u8; 24];
    process.read_into_buf(variant_addr, &mut buf).ok()?;
    let ty = u32::from_le_bytes(buf[0..4].try_into().ok()?);
    match ty {
        variant_type::NIL => Some(None),
        variant_type::OBJECT => {
            let obj = u64::from_le_bytes(
                buf[offsets::variant::OBJ_PTR as usize..offsets::variant::OBJ_PTR as usize + 8]
                    .try_into()
                    .ok()?,
            );
            Some((obj != 0).then(|| Address::new(obj)))
        }
        _ => None,
    }
}

/// Read an integer `Array` `Variant` and combine its elements into a `u64` bitmask.
///
/// - When `as_shift_bits` is `false`, elements are already power-of-2 bit flags (e.g., `GameState.items`, `GameState.open_doors`).
/// - When `as_shift_bits` is `true`, elements are sequential integer IDs `0..63` shifted as `1 << id`.
pub fn read_variant_int_array_mask(
    process: &Process,
    variant_addr: Address,
    as_shift_bits: bool,
) -> Option<u64> {
    let mut vbuf = [0u8; 16];
    process.read_into_buf(variant_addr, &mut vbuf).ok()?;
    let ty = u32::from_le_bytes(vbuf[0..4].try_into().ok()?);
    if ty != variant_type::ARRAY {
        return None;
    }

    let arr_priv = u64::from_le_bytes(vbuf[8..16].try_into().ok()?);
    if arr_priv == 0 {
        return None;
    }

    let cow_ptr = process
        .read::<u64>(Address::new(arr_priv) + offsets::array_private::ARRAY_COWDATA_PTR)
        .ok()?;
    if cow_ptr == 0 {
        return Some(0);
    }

    let len = process
        .read::<u64>(Address::new(cow_ptr.checked_sub(8)?))
        .ok()? as usize;
    if len == 0 {
        return Some(0);
    }
    if len > MAX_ARRAY_LEN {
        return None;
    }

    let mut mask = 0u64;
    let mut chunk_buf = [0u8; VARIANT_CHUNK_CAP * offsets::variant::STRIDE as usize];
    let mut offset = 0usize;

    while offset < len {
        let count = (len - offset).min(VARIANT_CHUNK_CAP);
        let byte_len = count * offsets::variant::STRIDE as usize;
        let addr = Address::new(cow_ptr + (offset as u64) * offsets::variant::STRIDE);
        process
            .read_into_buf(addr, &mut chunk_buf[..byte_len])
            .ok()?;

        for i in 0..count {
            let base = i * offsets::variant::STRIDE as usize;
            let elem_ty = u32::from_le_bytes(chunk_buf[base..base + 4].try_into().ok()?);
            if elem_ty == variant_type::INT {
                let val = i64::from_le_bytes(chunk_buf[base + 8..base + 16].try_into().ok()?);
                if as_shift_bits {
                    if (0..64).contains(&val) {
                        mask |= 1u64 << (val as u32);
                    }
                } else if val > 0 {
                    mask |= val as u64;
                }
            }
        }
        offset += count;
    }

    Some(mask)
}
