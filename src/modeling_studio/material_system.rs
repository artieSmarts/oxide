/// Material Property Database for the modeling studio
/// Provides material properties and physics-informed modeling capabilities
use crate::error_unified::OxideResult;
use crate::modeling_studio::materials;
use std::collections::HashMap;

/// Material properties for physics-informed modeling
///
/// This struct contains comprehensive material properties for advanced physics-informed modeling,
/// including mechanical, thermal, electrical, magnetic, optical, and specialized properties.
/// Based on materials science research from ASM Handbook, Springer Materials Science,
/// and peer-reviewed journals for accurate physical simulation.
#[derive(Debug, Clone)]
pub struct MaterialProperties {
    // Basic identification
    pub name: String,

    // === MECHANICAL PROPERTIES ===
    /// Young's modulus - measure of stiffness (Pa)
    pub youngs_modulus: f32,
    /// Poisson's ratio - lateral strain to axial strain ratio
    pub poisson_ratio: f32,
    /// Density - mass per unit volume (kg/m³)
    pub density: f32,
    /// Yield strength - stress at which plastic deformation begins (Pa)
    pub yield_strength: f32,
    /// Ultimate tensile strength - maximum stress before failure (Pa)
    pub ultimate_strength: f32,
    /// Shear modulus - ratio of shear stress to strain (Pa)
    pub shear_modulus: f32,
    /// Bulk modulus - resistance to compression (Pa)
    pub bulk_modulus: f32,
    /// Elongation at break - strain at failure (%)
    pub elongation_at_break: f32,
    /// Fatigue strength - stress limit for cyclic loading (Pa)
    pub fatigue_strength: f32,
    /// Fracture toughness - resistance to crack propagation (Pa·√m)
    pub fracture_toughness: f32,
    /// Hardness - resistance to indentation (Pa)
    pub hardness: f32,
    /// Impact strength - energy absorbed during fracture (J/m²)
    pub impact_strength: f32,
    /// Creep rate - time-dependent deformation (1/s)
    pub creep_rate: f32,
    /// Stress relaxation rate - stress decrease under constant strain (Pa/s)
    pub stress_relaxation_rate: f32,

    // === THERMAL PROPERTIES ===
    /// Thermal expansion coefficient - fractional change in size per temperature change (1/K)
    pub thermal_expansion: f32,
    /// Thermal conductivity - heat transfer rate (W/(m·K))
    pub thermal_conductivity: f32,
    /// Specific heat capacity - heat required to raise temperature (J/(kg·K))
    pub specific_heat_capacity: f32,
    /// Thermal diffusivity - rate of heat diffusion (m²/s)
    pub thermal_diffusivity: f32,
    /// Melting point - temperature for solid to liquid transition (K)
    pub melting_point: f32,
    /// Boiling point - temperature for liquid to gas transition (K)
    pub boiling_point: f32,
    /// Glass transition temperature - polymer softening point (K)
    pub glass_transition_temp: f32,
    /// Thermal shock resistance - ability to withstand temperature changes (K)
    pub thermal_shock_resistance: f32,
    /// Maximum service temperature - highest operational temperature (K)
    pub max_service_temp: f32,
    /// Minimum service temperature - lowest operational temperature (K)
    pub min_service_temp: f32,
    /// Thermal expansion anisotropy - direction-dependent expansion
    pub thermal_expansion_anisotropy: f32,

    // === ELECTRICAL PROPERTIES ===
    /// Electrical conductivity - ability to conduct electricity (S/m)
    pub electrical_conductivity: f32,
    /// Electrical resistivity - resistance to current flow (Ω·m)
    pub electrical_resistivity: f32,
    /// Dielectric constant - electric field permittivity factor
    pub dielectric_constant: f32,
    /// Dielectric strength - maximum electric field before breakdown (V/m)
    pub dielectric_strength: f32,
    /// Piezoelectric coefficient - charge generation under stress (C/N)
    pub piezoelectric_coefficient: f32,
    /// Ferroelectric polarization - spontaneous electric polarization (C/m²)
    pub ferroelectric_polarization: f32,
    /// Electrostrictive coefficient - strain under electric field (m²/V²)
    pub electrostrictive_coefficient: f32,
    /// Dielectric loss tangent - energy dissipation in AC fields
    pub dielectric_loss_tangent: f32,

    // === MAGNETIC PROPERTIES ===
    /// Magnetic permeability - degree of magnetization (H/m)
    pub magnetic_permeability: f32,
    /// Magnetic susceptibility - magnetization response to field
    pub magnetic_susceptibility: f32,
    /// Coercivity - field required to demagnetize (A/m)
    pub coercivity: f32,
    /// Remanence - magnetization remaining after field removal (T)
    pub remanence: f32,
    /// Saturation magnetization - maximum possible magnetization (A/m)
    pub saturation_magnetization: f32,
    /// Curie temperature - magnetic transition temperature (K)
    pub curie_temperature: f32,
    /// Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
    pub magnetic_anisotropy: f32,
    /// Magnetostriction - strain due to magnetization (ppm)
    pub magnetostriction: f32,

    // === OPTICAL PROPERTIES ===
    /// Refractive index - light bending capability
    pub refractive_index: f32,
    /// Optical absorption coefficient - light absorption rate (1/m)
    pub absorption_coefficient: f32,
    /// Optical reflectivity - fraction of light reflected
    pub reflectivity: f32,
    /// Transmittance - fraction of light transmitted
    pub transmittance: f32,
    /// Birefringence - double refraction property
    pub birefringence: f32,
    /// Photoelastic coefficient - stress-induced birefringence (1/Pa)
    pub photoelastic_coefficient: f32,
    /// Luminescence quantum yield - light emission efficiency
    pub luminescence_quantum_yield: f32,
    /// Optical bandgap - energy gap between valence and conduction bands (eV)
    pub optical_bandgap: f32,

    // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
    /// Corrosion rate - material degradation rate (mm/year)
    pub corrosion_rate: f32,
    /// Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
    pub oxidation_resistance: f32,
    /// Chemical resistance - resistance to chemical attack
    pub chemical_resistance: f32,
    /// pH resistance range - stable pH operating range
    pub ph_resistance_range: f32,
    /// Radiation resistance - stability under radiation (Gy)
    pub radiation_resistance: f32,
    /// UV resistance - stability under ultraviolet radiation
    pub uv_resistance: f32,
    /// Moisture absorption - water absorption capacity (%)
    pub moisture_absorption: f32,
    /// Gas permeability - gas diffusion rate (mol/(m·s·Pa))
    pub gas_permeability: f32,

    // === SPECIALIZED PROPERTIES ===
    /// Density anisotropy - density variation with direction
    pub density_anisotropy: f32,
    /// Surface energy - energy at material surface (J/m²)
    pub surface_energy: f32,
    /// Interfacial energy - energy at material interface (J/m²)
    pub interfacial_energy: f32,
    /// Work function - energy needed to remove electron (eV)
    pub work_function: f32,
    /// Electron affinity - energy change when electron is added (eV)
    pub electron_affinity: f32,
    /// Ionization energy - energy to remove electron (eV)
    pub ionization_energy: f32,
    /// Bandgap - energy gap for electronic transitions (eV)
    pub bandgap: f32,
    /// Carrier mobility - charge carrier movement rate (m²/(V·s))
    pub carrier_mobility: f32,
    /// Diffusion coefficient - atomic diffusion rate (m²/s)
    pub diffusion_coefficient: f32,
    /// Solubility - maximum solute concentration (kg/m³)
    pub solubility: f32,
    /// Swelling ratio - volume change due to absorption
    pub swelling_ratio: f32,
    /// Elastic anisotropy - direction-dependent elasticity
    pub elastic_anisotropy: f32,
    /// Acoustic velocity - sound wave propagation speed (m/s)
    pub acoustic_velocity: f32,
    /// Damping coefficient - vibration energy dissipation
    pub damping_coefficient: f32,
    /// Viscosity - resistance to flow (Pa·s)
    pub viscosity: f32,

    // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
    /// Acoustic impedance - resistance to sound wave propagation (Rayl)
    pub acoustic_impedance: f32,
    /// Attenuation coefficient - sound energy loss rate (Np/m)
    pub attenuation_coefficient: f32,
    /// Sound absorption coefficient - fraction of sound energy absorbed
    pub sound_absorption: f32,
    /// Acoustic anisotropy - direction-dependent sound propagation
    pub acoustic_anisotropy: f32,
    /// Longitudinal acoustic velocity - sound wave speed in material (m/s)
    pub longitudinal_acoustic_velocity: f32,

    // === RHEOLOGICAL & FLOW PROPERTIES ===
    /// Viscosity temperature coefficient - viscosity change with temperature (1/K)
    pub viscosity_temperature_coefficient: f32,
    /// Thixotropy - time-dependent viscosity recovery (s)
    pub thixotropy: f32,
    /// Rheopexy - time-dependent viscosity increase (s)
    pub rheopexy: f32,
    /// Yield stress - stress to initiate flow (Pa)
    pub yield_stress_rheo: f32,
    /// Consistency index - flow behavior measure (Pa·s^n)
    pub consistency_index: f32,

    // === ATOMIC & MOLECULAR PROPERTIES ===
    /// Atomic mass - mass per atom (u)
    pub atomic_mass: f32,
    /// Atomic radius - effective atomic size (pm)
    pub atomic_radius: f32,
    /// Electronegativity - tendency to attract electrons (Pauling scale)
    pub electronegativity: f32,
    /// Ionization potential - energy to remove electron (eV)
    pub ionization_potential_mol: f32,
    /// Crystal structure - primary crystal lattice type
    pub crystal_structure: f32,
    /// Lattice constants - unit cell dimensions (pm)
    pub lattice_constants: f32,

    // === THERMODYNAMIC PROPERTIES ===
    /// Entropy - measure of disorder (J/(mol·K))
    pub entropy: f32,
    /// Enthalpy of formation - heat of formation (kJ/mol)
    pub enthalpy_formation: f32,
    /// Gibbs free energy - thermodynamic potential (kJ/mol)
    pub gibbs_free_energy: f32,
    /// Specific volume - volume per unit mass (m³/kg)
    pub specific_volume: f32,
    /// Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
    pub isobaric_heat_capacity: f32,
    /// Isothermal compressibility - volume change under pressure (1/Pa)
    pub isothermal_compressibility: f32,

    // === MICROSTRUCTURE PROPERTIES ===
    /// Grain size - average crystal grain diameter (μm)
    pub grain_size: f32,
    /// Porosity - fraction of void space (%)
    pub porosity: f32,
    /// Particle size distribution - spread of particle sizes (μm)
    pub particle_size_distribution: f32,
    /// Surface roughness - average surface irregularity (μm)
    pub surface_roughness: f32,
    /// Contact angle - liquid-solid interface angle (rad)
    pub contact_angle: f32,

    // === ADVANCED ELECTRICAL PROPERTIES ===
    /// Seebeck coefficient - thermoelectric voltage (V/K)
    pub seebeck_coefficient: f32,
    /// Peltier coefficient - heat absorbed per charge (V)
    pub peltier_coefficient: f32,
    /// Thomson coefficient - reversible heat generation (V/K)
    pub thomson_coefficient: f32,
    /// Hall coefficient - voltage under magnetic field (m³/C)
    pub hall_coefficient: f32,
    /// Magnetoresistance - resistance change under magnetic field (%)
    pub magnetoresistance: f32,

    // === ADVANCED MAGNETIC PROPERTIES ===
    /// Magnetic moment - magnetic dipole moment (A·m²)
    pub magnetic_moment: f32,
    /// Exchange coupling - interaction between magnetic moments (J)
    pub exchange_coupling: f32,
    /// Anisotropy energy - energy to magnetize along easy axis (J/m³)
    pub anisotropy_energy: f32,
    /// Domain wall energy - energy at magnetic domain boundary (J/m²)
    pub domain_wall_energy: f32,

    // === ADVANCED OPTICAL PROPERTIES ===
    /// Extinction coefficient - light absorption plus scattering (1/m)
    pub extinction_coefficient: f32,
    /// Scattering coefficient - light scattering rate (1/m)
    pub scattering_coefficient: f32,
    /// Asymmetry parameter - average scattering angle cosine
    pub asymmetry_parameter: f32,
    /// Optical rotation - rotation of polarized light (°/mm)
    pub optical_rotation: f32,
    /// Nonlinear susceptibility - nonlinear optical response (m²/V²)
    pub nonlinear_susceptibility: f32,

    // === TRIBOLOGICAL & WEAR PROPERTIES ===
    /// Friction coefficient - resistance to sliding (dimensionless)
    pub friction_coefficient: f32,
    /// Wear rate - material loss rate (mm³/N·m)
    pub wear_rate: f32,
    /// Thermal expansion anisotropy ratio - directional expansion difference
    pub thermal_expansion_anisotropy_ratio: f32,
    /// Contact stiffness - deformation under load (N/m)
    pub contact_stiffness: f32,

    // === STRUCTURAL & COMPOSITE PROPERTIES ===
    /// Fiber volume fraction - fraction of fiber in composite (%)
    pub fiber_volume_fraction: f32,
    /// Matrix properties factor - matrix contribution to composite behavior
    pub matrix_properties_factor: f32,
    /// Interface strength - bond strength between phases (Pa)
    pub interface_strength: f32,
    /// Layer thickness - individual layer thickness in laminate (μm)
    pub layer_thickness: f32,
    /// Aspect ratio - length to diameter ratio of reinforcement
    pub aspect_ratio: f32,

    // === ADVANCED MECHANICAL PROPERTIES ===
    /// Endurance limit - stress level for infinite fatigue life (Pa)
    pub endurance_limit: f32,
    /// S-N curve slope - fatigue life parameter
    pub sn_curve_slope: f32,
    /// Stress rupture life - time to failure under constant stress (h)
    pub stress_rupture_life: f32,
    /// Vickers hardness - diamond pyramid hardness test (HV)
    pub vickers_hardness: f32,
    /// Brinell hardness - ball indentation hardness test (HB)
    pub brinell_hardness: f32,
    /// Rockwell hardness - Rockwell scale hardness test (HR)
    pub rockwell_hardness: f32,
    /// Strain rate sensitivity - plastic flow stress rate dependence
    pub strain_rate_sensitivity: f32,
    /// Cyclic hardening coefficient - fatigue hardening parameter
    pub cyclic_hardening_coefficient: f32,
    /// Low cycle fatigue parameter - strain-controlled fatigue life
    pub low_cycle_fatigue_parameter: f32,

    // === THERMO-PHYSICAL PROPERTIES ===
    /// Emissivity - thermal radiation emission capability
    pub emissivity: f32,
    /// Grüneisen parameter - thermal expansion related thermodynamic parameter
    pub gruneisen_parameter: f32,
    /// Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
    pub heat_capacity_ratio: f32,
    /// Thermal stress coefficient - stress from temperature gradient (Pa/K)
    pub thermal_stress_coefficient: f32,
    /// Thermal cycling resistance - ability to withstand temperature cycling
    pub thermal_cycling_resistance: f32,
    /// Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
    pub heat_transfer_coefficient: f32,

    // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
    /// Complex permittivity real part - electric field storage capability
    pub complex_permittivity_real: f32,
    /// Complex permittivity imaginary part - electric field energy loss
    pub complex_permittivity_imag: f32,
    /// Complex permeability real part - magnetic field storage capability
    pub complex_permeability_real: f32,
    /// Complex permeability imaginary part - magnetic field energy loss
    pub complex_permeability_imag: f32,
    /// Electromagnetic surface resistance - high-frequency surface impedance (Ω)
    pub electromagnetic_surface_resistance: f32,
    /// Spin polarization - electron spin alignment for magnetic materials
    pub spin_polarization: f32,
    /// Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
    pub magneto_optic_coefficient: f32,
    /// Electro-optic coefficient - electric field induced optical activity (m/V)
    pub electro_optic_coefficient: f32,

    // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
    /// Surface roughness Ra - arithmetic mean surface roughness (μm)
    pub surface_roughness_ra: f32,
    /// Surface roughness Rz - maximum height surface roughness (μm)
    pub surface_roughness_rz: f32,
    /// Adhesion work - energy required to separate interfaces (J/m²)
    pub adhesion_work: f32,
    /// Fretting wear resistance - resistance to small amplitude oscillation wear
    pub fretting_wear_resistance: f32,
    /// Surface energy dispersive component - London dispersion force contribution (J/m²)
    pub surface_energy_dispersive: f32,
    /// Surface energy polar component - dipole interaction contribution (J/m²)
    pub surface_energy_polar: f32,

    // === TEMPERATURE-DEPENDENT PROPERTIES ===
    /// Temperature coefficient of resistivity - resistivity change with temperature (1/K)
    pub temp_coeff_resistivity: f32,
    /// Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
    pub temp_coeff_thermal_expansion: f32,
    /// Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
    pub temp_coeff_youngs_modulus: f32,
    /// Austenite formation temperature - phase transformation start temperature (K)
    pub austenite_temp: f32,
    /// Martensite start temperature - martensitic transformation temperature (K)
    pub martensite_start_temp: f32,
    /// Eutectoid temperature - phase transformation equilibrium temperature (K)
    pub eutectoid_temp: f32,
    /// Precipitation hardening temperature - second phase formation temperature (K)
    pub precipitation_temp: f32,
    /// Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
    pub temp_dependent_diffusion_coeff: f32,

    // === ADVANCED SMART MATERIALS PROPERTIES ===
    /// Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
    pub pyroelectric_coefficient: f32,
    /// Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
    pub ferroelectric_remanent_polarization: f32,
    /// Ferroelectric coercive field - field needed to switch polarization (kV/mm)
    pub ferroelectric_coercive_field: f32,
    /// Electroactive polymer actuation strain - strain under electric field (%)
    pub electroactive_actuation_strain: f32,
    /// Electroactive polymer response time - time to reach 90% actuation (ms)
    pub electroactive_response_time: f32,
    /// Shape memory transformation temperature - phase transition temperature (K)
    pub shape_memory_transformation_temp: f32,
    /// Shape memory recovery strain - strain recovery capability (%)
    pub shape_memory_recovery_strain: f32,
    /// Magnetostrictive coefficient - strain under magnetic field (ppm/T)
    pub magnetostrictive_coefficient: f32,
    /// Curie-Weiss constant - ferroelectric phase transition parameter (K)
    pub curie_weiss_constant: f32,
    /// Dielectric transition temperature - paraelectric-ferroelectric transition (K)
    pub dielectric_transition_temp: f32,
}

/// Material Property Database
#[derive(Debug)]
pub struct MaterialPropertyDatabase {
    materials: HashMap<String, MaterialProperties>,
}

impl MaterialPropertyDatabase {
    /// Create a new material property database
    pub fn new() -> OxideResult<Self> {
        let mut database = MaterialPropertyDatabase {
            materials: HashMap::new(),
        };

        // Add some default materials
        database.add_default_materials()?;

        Ok(database)
    }

    /// Add default materials to the database using modular material definitions
    fn add_default_materials(&mut self) -> OxideResult<()> {
        // Use the materials module to get material properties
        let steel = materials::get_material_by_name("steel")?;
        let aluminum = materials::get_material_by_name("aluminum")?;
        let titanium = materials::get_material_by_name("titanium")?;

        // Add materials to the database
        self.materials.insert("steel".to_string(), steel);
        self.materials.insert("aluminum".to_string(), aluminum);
        self.materials.insert("titanium".to_string(), titanium);

        Ok(())
    }

    /// Get material properties by name
    pub fn get_material(&self, name: &str) -> OxideResult<&MaterialProperties> {
        self.materials.get(name).ok_or_else(|| {
            crate::error_unified::Error::Unknown(format!("Material '{}' not found", name).into())
        })
    }

    /// Add a new material to the database
    pub fn add_material(&mut self, material: MaterialProperties) -> OxideResult<()> {
        self.materials.insert(material.name.clone(), material);
        Ok(())
    }

    /// List all available materials
    pub fn list_materials(&self) -> Vec<String> {
        self.materials.keys().cloned().collect()
    }

    /// Get comprehensive material properties with all 143 properties
    /// This method provides access to the full research-grade material data
    pub fn get_comprehensive_material(&self, name: &str) -> OxideResult<&MaterialProperties> {
        self.get_material(name)
    }
}

impl Default for MaterialPropertyDatabase {
    fn default() -> Self {
        MaterialPropertyDatabase::new().unwrap_or_else(|_| MaterialPropertyDatabase {
            materials: HashMap::new(),
        })
    }
}
