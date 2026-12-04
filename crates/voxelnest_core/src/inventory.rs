//! Inventory, crafting, smelting.
use crate::content::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ItemStack { pub item: ItemId, pub count: u16, pub dur: u16 }
impl ItemStack { pub fn new(c: &Content, item: ItemId, count: u16) -> Self { ItemStack { item, count, dur: c.it(item).json.durability } } }

pub const SLOTS: usize = 36;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory { pub slots: Vec<Option<ItemStack>>, pub armor: [Option<ItemStack>; 4], pub selected: usize }
impl Default for Inventory { fn default() -> Self { Inventory { slots: vec![None; SLOTS], armor: [None; 4], selected: 0 } } }
impl Inventory {
    pub fn held(&self) -> Option<ItemStack> { self.slots[self.selected] }
    /// Tambah item; kembalikan sisa yang tidak muat. Hotbar (0-8) diprioritaskan.
    pub fn add(&mut self, c: &Content, item: ItemId, mut count: u16, dur: u16) -> u16 {
        let max = c.it(item).json.stack.max(1);
        if max > 1 { for s in self.slots.iter_mut().flatten() { if s.item == item && s.count < max { let n = (max - s.count).min(count); s.count += n; count -= n; if count == 0 { return 0; } } } }
        for s in self.slots.iter_mut() { if s.is_none() { let n = max.min(count); *s = Some(ItemStack { item, count: n, dur }); count -= n; if count == 0 { return 0; } } }
        count
    }
    pub fn count(&self, item: ItemId) -> u32 { self.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count as u32).sum() }
    pub fn remove(&mut self, item: ItemId, mut n: u32) -> bool {
        if self.count(item) < n { return false; }
        for s in self.slots.iter_mut().rev() { if let Some(st) = s { if st.item == item { let t = (st.count as u32).min(n); st.count -= t as u16; n -= t; if st.count == 0 { *s = None; } if n == 0 { break; } } } }
        true
    }
    pub fn take_selected(&mut self, n: u16) -> Option<ItemStack> { let s = self.slots[self.selected].as_mut()?; let n = n.min(s.count); s.count -= n; let r = ItemStack { count: n, ..*s }; if s.count == 0 { self.slots[self.selected] = None; } Some(r) }
    pub fn defense(&self, c: &Content) -> u32 { self.armor.iter().flatten().map(|s| c.it(s.item).json.defense as u32).sum() }
    pub fn can_craft(&self, r: &Recipe) -> bool { r.ing.iter().all(|(i, n)| self.count(*i) >= *n as u32) }
    pub fn craft(&mut self, c: &Content, r: &Recipe) -> bool {
        if !self.can_craft(r) { return false; }
        // pastikan ada ruang
        let mut probe = self.clone(); for (i, n) in &r.ing { probe.remove(*i, *n as u32); }
        if probe.add(c, r.out, r.count, c.it(r.out).json.durability) > 0 { return false; }
        *self = probe; true
    }
    pub fn swap(&mut self, a: usize, b: usize) { self.slots.swap(a, b); }
    /// Pasang armor dari slot inventori; mengembalikan true bila berhasil.
    pub fn equip(&mut self, c: &Content, slot: usize) -> bool {
        let Some(s) = self.slots[slot] else { return false }; let d = &c.it(s.item).json; if d.kind != "armor" { return false; }
        let a = d.slot as usize; let old = self.armor[a]; self.armor[a] = Some(s); self.slots[slot] = old; true
    }
    pub fn unequip(&mut self, c: &Content, a: usize) -> bool { if let Some(s) = self.armor[a] { if self.add(c, s.item, 1, s.dur) == 0 { self.armor[a] = None; return true; } } false }
}
pub fn recipes_for<'a>(c: &'a Content, workbench: bool) -> impl Iterator<Item = (usize, &'a Recipe)> { c.recipes.iter().enumerate().filter(move |(_, r)| workbench || !r.workbench) }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Furnace { pub input: Option<ItemStack>, pub fuel: Option<ItemStack>, pub output: Option<ItemStack>, pub burn: f32, pub burn_max: f32, pub cook: f32 }
impl Furnace {
    pub fn lit(&self) -> bool { self.burn > 0.0 }
    /// Mengembalikan true bila status menyala berubah.
    pub fn tick(&mut self, c: &Content, dt: f32) -> bool {
        let was = self.lit();
        let recipe = self.input.and_then(|s| c.smelt.get(&s.item).copied());
        let can_out = |f: &Furnace, o: ItemId| f.output.map_or(true, |s| s.item == o && s.count < c.it(o).json.stack.max(1));
        let can = recipe.map_or(false, |(o, _)| can_out(self, o));
        if self.burn <= 0.0 && can { if let Some(f) = self.fuel { if let Some(&t) = c.fuel.get(&f.item) { self.burn = t; self.burn_max = t; let s = self.fuel.as_mut().unwrap(); s.count -= 1; if s.count == 0 { self.fuel = None; } } } }
        if self.burn > 0.0 { self.burn -= dt; if can { self.cook += dt; if let Some((o, t)) = recipe { if self.cook >= t { self.cook = 0.0;
            let mut i = self.input.unwrap(); i.count -= 1; self.input = if i.count == 0 { None } else { Some(i) };
            match &mut self.output { Some(s) => s.count += 1, None => self.output = Some(ItemStack::new(c, o, 1)) } } } } else { self.cook = 0.0; } }
        else { self.cook = (self.cook - dt * 2.0).max(0.0); }
        if self.burn < 0.0 { self.burn = 0.0; }
        was != self.lit()
    }
}
