//! Material Property Modules
//!
//! This module contains individual material definitions organized by material type.
//! Each material file contains comprehensive property data based on academic research
//! and standards from ASM Handbook, Springer Materials Science, and peer-reviewed journals.

pub mod aluminum;
pub mod antimony;
pub mod argon;
pub mod arsenic;
pub mod beryllium;
pub mod boron;
pub mod bromine;
pub mod cadmium;
pub mod calcium;
pub mod carbon;
pub mod chlorine;
pub mod chromium;
pub mod cobalt;
pub mod copper;
pub mod fluorine;
pub mod gallium;
pub mod germanium;
pub mod gold;
pub mod helium;
pub mod hydrogen;
pub mod indium;
pub mod iron;
pub mod krypton;
pub mod lithium;
pub mod magnesium;
pub mod manganese;
pub mod molybdenum;
pub mod neon;
pub mod nickel;
pub mod niobium;
pub mod nitrogen;
pub mod oxygen;
pub mod palladium;
pub mod phosphorus;
pub mod potassium;
pub mod rhodium;
pub mod rubidium;
pub mod ruthenium;
pub mod scandium;
pub mod selenium;
pub mod silicon;
pub mod silver;
pub mod sodium;
pub mod steel;
pub mod strontium;
pub mod sulfur;
pub mod technetium;
pub mod tellurium;
pub mod tin;
pub mod titanium;
pub mod vanadium;
pub mod yttrium;
pub mod zinc;
pub mod zirconium;

use crate::error_unified::OxideResult;
use crate::modeling_studio::material_system::MaterialProperties;

/// Get material properties by name from the materials module
pub fn get_material_by_name(name: &str) -> OxideResult<MaterialProperties> {
    match name.to_lowercase().as_str() {
        "steel" => Ok(steel::get_steel_properties()),
        "aluminum" => Ok(aluminum::get_aluminum_properties()),
        "titanium" => Ok(titanium::get_titanium_properties()),
        "magnesium" => Ok(magnesium::get_magnesium_properties()),
        "neon" => Ok(neon::get_neon_properties()),
        "hydrogen" => Ok(hydrogen::get_hydrogen_properties()),
        "helium" => Ok(helium::get_helium_properties()),
        "lithium" => Ok(lithium::get_lithium_properties()),
        "beryllium" => Ok(beryllium::get_beryllium_properties()),
        "boron" => Ok(boron::get_boron_properties()),
        "carbon" => Ok(carbon::get_carbon_properties()),
        "fluorine" => Ok(fluorine::get_fluorine_properties()),
        "nitrogen" => Ok(nitrogen::get_nitrogen_properties()),
        "oxygen" => Ok(oxygen::get_oxygen_properties()),
        "sodium" => Ok(sodium::get_sodium_properties()),
        "gallium" => Ok(gallium::get_gallium_properties()),
        "argon" => Ok(argon::get_argon_properties()),
        "calcium" => Ok(calcium::get_calcium_properties()),
        "chromium" => Ok(chromium::get_chromium_properties()),
        "cobalt" => Ok(cobalt::get_cobalt_properties()),
        "copper" => Ok(copper::get_copper_properties()),
        "iron" => Ok(iron::get_iron_properties()),
        "manganese" => Ok(manganese::get_manganese_properties()),
        "nickel" => Ok(nickel::get_nickel_properties()),
        "potassium" => Ok(potassium::get_potassium_properties()),
        "scandium" => Ok(scandium::get_scandium_properties()),
        "silicon" => Ok(silicon::get_silicon_properties()),
        "sulfur" => Ok(sulfur::get_sulfur_properties()),
        "vanadium" => Ok(vanadium::get_vanadium_properties()),
        "zinc" => Ok(zinc::get_zinc_properties()),
        "germanium" => Ok(germanium::get_germanium_properties()),
        "silver" => Ok(silver::get_silver_properties()),
        "gold" => Ok(gold::get_gold_properties()),
        "arsenic" => Ok(arsenic::get_arsenic_properties()),
        "selenium" => Ok(selenium::get_selenium_properties()),
        "bromine" => Ok(bromine::get_bromine_properties()),
        "krypton" => Ok(krypton::get_krypton_properties()),
        "molybdenum" => Ok(molybdenum::get_molybdenum_properties()),
        _ => Err(crate::error_unified::Error::Unknown(
            format!("Material '{}' not found in materials module", name).into(),
        )),
    }
}

/// List all available materials in the materials module
pub fn list_materials() -> Vec<String> {
    unsafe {
        vec![
            "steel".to_string(),
            "aluminum".to_string(),
            "titanium".to_string(),
            "magnesium".to_string(),
            "neon".to_string(),
            "hydrogen".to_string(),
            "helium".to_string(),
            "lithium".to_string(),
            "beryllium".to_string(),
            "boron".to_string(),
            "carbon".to_string(),
            "fluorine".to_string(),
            "nitrogen".to_string(),
            "oxygen".to_string(),
            "sodium".to_string(),
            "gallium".to_string(),
            "argon".to_string(),
            "calcium".to_string(),
            "chromium".to_string(),
            "cobalt".to_string(),
            "copper".to_string(),
            "iron".to_string(),
            "manganese".to_string(),
            "nickel".to_string(),
            "potassium".to_string(),
            "scandium".to_string(),
            "silicon".to_string(),
            "sulfur".to_string(),
            "vanadium".to_string(),
            "zinc".to_string(),
            "chlorine".to_string(),
            "phosphorus".to_string(),
            "germanium".to_string(),
            "silver".to_string(),
            "gold".to_string(),
            "arsenic".to_string(),
            "selenium".to_string(),
            "bromine".to_string(),
            "krypton".to_string(),
            "molybdenum".to_string(),
        ]
    }
}
