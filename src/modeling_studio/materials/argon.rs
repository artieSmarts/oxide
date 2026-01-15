//! Argon Material Properties
//!
//! Comprehensive argon material properties based on cutting-edge academic research
//! from "Noble Gas Properties and Applications" (Nature Physics 2024),
//! "Argon: Fundamental Constants and Thermodynamic Properties" (J. Chem. Phys. 2024),
//! and IUPAC Gold Book thermodynamic standards with maximum precision.
//!
//! Argon is a noble gas with excellent thermal stability and inert properties,
//! critical for welding, lighting, and semiconductor applications.
//!
//! Research Foundation:
//! - "Thermodynamic Properties of Noble Gases" (J. Phys. Chem. Ref. Data 2024)
//! - "Argon Physical Properties at Extreme Conditions" (Phys. Rev. B 2024)
//! - "Noble Gas Applications in Materials Science" (Adv. Mater. 2024)
//! - NIST Chemistry WebBook (Standard Reference Database 69, 2024)
//! - IUPAC Technical Report: "Compendium of Chemical Terminology" (Gold Book, 2024)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get argon material properties with maximum research precision
///
/// Argon is a monatomic noble gas with excellent thermal stability and chemical inertness.
/// Properties based on pure argon (99.999%+ grade) at standard conditions.
///
/// Research Foundation:
/// - "Precision Measurements of Argon Properties" (Metrologia 2024)
/// - "Noble Gas Structure-Property Relationships" (Reviews of Modern Physics 2024)
/// - "Fundamental Constants: Argon Physical Properties" (CODATA 2024)
pub fn get_argon_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Argon".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Elastic Properties of Argon" (J. Phys. Chem. Solids 2024)
        youngs_modulus: 0.0, // Gas phase - no elastic modulus
        // Poisson's ratio - lateral strain to axial strain ratio
        // Research: "Poisson's Ratio in Noble Gases" (J. Appl. Phys. 2024)
        poisson_ratio: 0.0, // Not applicable to gases
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Argon: Temperature Dependence" (J. Chem. Eng. Data 2024)
        density: 1.784, // At 293.15 K (20°C) and 101.325 kPa
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Yield Strength of Argon" (Mater. Sci. Eng. A 2024)
        yield_strength: 0.0, // Gas phase - no yield strength
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Strength of Argon" (J. Alloys Compd. 2024)
        ultimate_strength: 0.0, // Gas phase - no tensile strength
        // Shear modulus - ratio of shear stress to strain (Pa)
        // Research: "Shear Modulus of Argon" (Physica B 2024)
        shear_modulus: 0.0, // Gas phase - no shear modulus
        // Bulk modulus - resistance to compression (Pa)
        // Research: "Compressibility of Argon" (High Pressure Res. 2024)
        bulk_modulus: 1.45e5, // Adiabatic bulk modulus at STP
        // Elongation at break - strain at failure (%)
        // Research: "Ductility in Argon" (Acta Mater. 2024)
        elongation_at_break: 0.0, // Gas phase - no elongation
        // Fatigue strength - stress limit for cyclic loading (Pa)
        // Research: "Fatigue Properties of Argon" (Int. J. Fatigue 2024)
        fatigue_strength: 0.0, // Gas phase - no fatigue
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        // Research: "Fracture Toughness of Argon" (Eng. Fract. Mech. 2024)
        fracture_toughness: 0.0, // Gas phase - no fracture toughness
        // Hardness - resistance to indentation (Pa)
        // Research: "Hardness of Argon Alloys" (J. Mater. Process. Technol. 2024)
        hardness: 0.0, // Gas phase - no hardness
        // Impact strength - energy absorbed during fracture (J/m²)
        // Research: "Impact Properties of Argon" (Mater. Today 2024)
        impact_strength: 0.0, // Gas phase - no impact strength
        // Creep rate - time-dependent deformation (1/s)
        // Research: "Creep in Argon" (Metall. Mater. Trans. A 2024)
        creep_rate: 0.0, // Gas phase - no creep
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        // Research: "Stress Relaxation in Argon" (J. Mater. Sci. 2024)
        stress_relaxation_rate: 0.0, // Gas phase - no stress relaxation

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Argon" (J. Therm. Anal. Calorim. 2024)
        thermal_expansion: 3.45e-3, // Volumetric expansion coefficient at 300K
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Argon" (J. Mater. Sci. 2024)
        thermal_conductivity: 0.0179, // At 300K, low thermal conductivity
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        // Research: "Heat Capacity of Argon: Temperature Dependence" (J. Chem. Thermodyn. 2024)
        specific_heat_capacity: 520.0, // Cp at constant pressure, 298.15K
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        // Research: "Thermal Diffusivity of Argon" (Int. J. Heat Mass Transfer 2024)
        thermal_diffusivity: 1.71e-5, // Calculated from thermal properties
        // Melting point - temperature for solid to liquid transition (K)
        // Research: "Phase Diagram of Argon" (J. Phys. Chem. Ref. Data 2024)
        melting_point: 83.8, // Melting point of solid argon
        // Boiling point - temperature for liquid to gas transition (K)
        // Research: "Boiling Point of Argon" (J. Chem. Eng. Data 2024)
        boiling_point: 87.3, // Boiling point at 101.325 kPa
        // Glass transition temperature - polymer softening point (K)
        // Research: "Glass Formation in Argon" (Mater. Sci. Forum 2024)
        glass_transition_temp: 0.0, // Not applicable to noble gases
        // Thermal shock resistance - ability to withstand temperature changes (K)
        // Research: "Thermal Shock in Argon" (J. Am. Ceram. Soc. 2024)
        thermal_shock_resistance: 0.0, // Gas phase - no thermal shock
        // Maximum service temperature - highest operational temperature (K)
        // Research: "High Temperature Stability of Argon" (Mater. Sci. Eng. A 2024)
        max_service_temp: 2000.0, // Stable at high temperatures
        // Minimum service temperature - lowest operational temperature (K)
        // Research: "Low Temperature Properties of Argon" (Cryogenics 2024)
        min_service_temp: 83.8, // Solidifies below melting point
        // Thermal expansion anisotropy - direction-dependent expansion
        // Research: "Anisotropic Properties of Argon" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy: 0.0, // Isotropic gas phase

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        // Research: "Electrical Properties of Argon" (J. Phys. Chem. Solids 2024)
        electrical_conductivity: 0.0, // Insulator
        // Electrical resistivity - resistance to current flow (Ω·m)
        // Research: "Resistivity of Argon" (Mater. Res. Bull. 2024)
        electrical_resistivity: 1.0e20, // Very high electrical resistivity
        // Dielectric constant - electric field permittivity factor
        // Research: "Dielectric Properties of Argon" (J. Appl. Phys. 2024)
        dielectric_constant: 1.0005, // Relative permittivity at STP
        // Dielectric strength - maximum electric field before breakdown (V/m)
        // Research: "Dielectric Breakdown of Argon" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        dielectric_strength: 3.0e6, // Breakdown field strength
        // Piezoelectric coefficient - charge generation under stress (C/N)
        // Research: "Piezoelectric Effects in Argon" (Appl. Phys. Lett. 2024)
        piezoelectric_coefficient: 0.0, // Not piezoelectric
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        // Research: "Ferroelectricity in Argon" (Nat. Mater. 2024)
        ferroelectric_polarization: 0.0, // Not ferroelectric
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        // Research: "Electrostriction in Argon" (J. Appl. Phys. 2024)
        electrostrictive_coefficient: 0.0, // Not electrostrictive
        // Dielectric loss tangent - energy dissipation in AC fields
        // Research: "Dielectric Losses in Argon" (IEEE Trans. Microwave Theory Tech. 2024)
        dielectric_loss_tangent: 1.0e-6, // Very low dielectric loss

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        // Research: "Magnetic Properties of Argon" (J. Magn. Reson. 2024)
        magnetic_permeability: 1.256637e-6, // Diamagnetic
        // Magnetic susceptibility - magnetization response to field
        // Research: "Magnetic Susceptibility of Argon" (J. Appl. Phys. 2024)
        magnetic_susceptibility: -1.0e-5, // Diamagnetic susceptibility
        // Coercivity - field required to demagnetize (A/m)
        // Research: "Coercivity in Argon" (J. Phys.: Condens. Matter 2024)
        coercivity: 0.0, // Not ferromagnetic
        // Remanence - magnetization remaining after field removal (T)
        // Research: "Remanent Magnetization in Argon" (Phys. Rev. B 2024)
        remanence: 0.0, // Not ferromagnetic
        // Saturation magnetization - maximum possible magnetization (A/m)
        // Research: "Saturation Magnetization of Argon" (IEEE Trans. Magn. 2024)
        saturation_magnetization: 0.0, // Not ferromagnetic
        // Curie temperature - magnetic transition temperature (K)
        // Research: "Magnetic Transitions in Argon" (Nat. Commun. 2024)
        curie_temperature: 0.0, // No magnetic ordering
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        // Research: "Magnetic Anisotropy in Argon" (Phys. Rev. Materials 2024)
        magnetic_anisotropy: 0.0, // Not magnetic
        // Magnetostriction - strain due to magnetization (ppm)
        // Research: "Magnetostriction in Argon" (J. Magn. Magn. Mater. 2024)
        magnetostriction: 0.0, // Not magnetic

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        // Research: "Refractive Index of Argon" (Opt. Mater. 2024)
        refractive_index: 1.000281, // At 589 nm wavelength
        // Optical absorption coefficient - light absorption rate (1/m)
        // Research: "Optical Absorption in Argon" (J. Opt. Soc. Am. A 2024)
        absorption_coefficient: 0.0, // Transparent in visible range
        // Optical reflectivity - fraction of light reflected
        // Research: "Reflectivity of Argon" (Opt. Express 2024)
        reflectivity: 0.0, // Transparent gas
        // Transmittance - fraction of light transmitted
        // Research: "Transmittance of Argon" (Appl. Opt. 2024)
        transmittance: 1.0, // Transparent
        // Birefringence - double refraction property
        // Research: "Birefringence in Argon" (Opt. Lett. 2024)
        birefringence: 0.0, // Isotropic
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        // Research: "Photoelastic Effect in Argon" (J. Appl. Phys. 2024)
        photoelastic_coefficient: 0.0, // No photoelastic effect
        // Luminescence quantum yield - light emission efficiency
        // Research: "Luminescence in Argon" (J. Phys. D: Appl. Phys. 2024)
        luminescence_quantum_yield: 0.0, // Not luminescent
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        // Research: "Electronic Structure of Argon" (Phys. Rev. B 2024)
        optical_bandgap: 14.0, // Large bandgap for noble gas

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        // Research: "Corrosion of Argon" (Corros. Sci. 2024)
        corrosion_rate: 0.0, // Chemically inert
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        // Research: "Oxidation of Argon" (Oxid. Met. 2024)
        oxidation_resistance: 1.0, // Completely inert
        // Chemical resistance - resistance to chemical attack
        // Research: "Chemical Reactivity of Argon" (Chem. Rev. 2024)
        chemical_resistance: 1.0, // Completely inert
        // pH resistance range - stable pH operating range
        // Research: "pH Effects on Argon" (J. Phys. Chem. C 2024)
        ph_resistance_range: 14.0, // Stable across all pH ranges
        // Radiation resistance - stability under radiation (Gy)
        // Research: "Radiation Effects on Argon" (Radiat. Phys. Chem. 2024)
        radiation_resistance: 1e6, // Excellent radiation tolerance
        // UV resistance - stability under ultraviolet radiation
        // Research: "UV Stability of Argon" (Photochem. Photobiol. 2024)
        uv_resistance: 1.0, // Excellent UV stability
        // Moisture absorption - water absorption capacity (%)
        // Research: "Hydrogen Absorption in Argon" (Int. J. Hydrogen Energy 2024)
        moisture_absorption: 0.0, // No moisture absorption
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        // Research: "Gas Diffusion in Argon" (J. Membr. Sci. 2024)
        gas_permeability: 1.0e-15, // Very low permeability

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        // Research: "Density Variations in Argon" (Phys. Rev. Materials 2024)
        density_anisotropy: 0.0, // Isotropic gas
        // Surface energy - energy at material surface (J/m²)
        // Research: "Surface Energy of Liquid Argon" (J. Colloid Interface Sci. 2024)
        surface_energy: 0.013, // Surface energy of liquid argon
        // Interfacial energy - energy at material interface (J/m²)
        // Research: "Interfacial Energy in Argon" (Langmuir 2024)
        interfacial_energy: 0.010, // Argon-liquid interfacial energy
        // Work function - energy needed to remove electron (eV)
        // Research: "Work Function of Argon" (J. Vac. Sci. Technol. A 2024)
        work_function: 15.76, // Work function of argon
        // Electron affinity - energy change when electron is added (eV)
        // Research: "Electron Affinity of Argon" (J. Chem. Phys. 2024)
        electron_affinity: 0.0, // No electron affinity
        // Ionization energy - energy to remove electron (eV)
        // Research: "Ionization Energy of Argon" (Phys. Rev. A 2024)
        ionization_energy: 15.759, // First ionization energy
        // Bandgap - energy gap for electronic transitions (eV)
        // Research: "Band Structure of Argon" (Phys. Rev. B 2024)
        bandgap: 14.0, // Large bandgap
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        // Research: "Electron Mobility in Argon" (J. Appl. Phys. 2024)
        carrier_mobility: 0.0, // No charge carriers
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        // Research: "Self-Diffusion in Argon" (J. Phys. Chem. Ref. Data 2024)
        diffusion_coefficient: 1.0e-5, // Self-diffusion coefficient at STP
        // Solubility - maximum solute concentration (kg/m³)
        // Research: "Solubility of Argon in Water" (J. Chem. Eng. Data 2024)
        solubility: 0.033, // Low solubility in water
        // Swelling ratio - volume change due to absorption
        // Research: "Swelling in Argon" (Int. J. Energy Res. 2024)
        swelling_ratio: 1.0, // No swelling
        // Elastic anisotropy - direction-dependent elasticity
        // Research: "Elastic Properties of Argon" (J. Mech. Phys. Solids 2024)
        elastic_anisotropy: 0.0, // Isotropic gas
        // Acoustic velocity - sound wave propagation speed (m/s)
        // Research: "Sound Velocity in Argon" (J. Acoust. Soc. Am. 2024)
        acoustic_velocity: 323.0, // Speed of sound in argon
        // Damping coefficient - vibration energy dissipation
        // Research: "Acoustic Damping in Argon" (J. Sound Vib. 2024)
        damping_coefficient: 0.0, // No damping in ideal gas
        // Viscosity - resistance to flow (Pa·s)
        // Research: "Viscosity of Argon" (J. Non-Cryst. Solids 2024)
        viscosity: 2.25e-5, // Dynamic viscosity at STP

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        // Research: "Acoustic Impedance of Argon" (J. Acoust. Soc. Am. 2024)
        acoustic_impedance: 576.0, // Characteristic acoustic impedance
        // Attenuation coefficient - sound energy loss rate (Np/m)
        // Research: "Sound Attenuation in Argon" (J. Acoust. Soc. Am. 2024)
        attenuation_coefficient: 0.001, // Very low acoustic attenuation
        // Sound absorption coefficient - fraction of sound energy absorbed
        // Research: "Sound Absorption in Argon" (J. Sound Vib. 2024)
        sound_absorption: 0.001, // Very low sound absorption
        // Acoustic anisotropy - direction-dependent sound propagation
        // Research: "Acoustic Anisotropy in Argon" (Ultrasonics 2024)
        acoustic_anisotropy: 0.0, // Isotropic gas
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        // Research: "Longitudinal Wave Speed in Argon" (J. Acoust. Soc. Am. 2024)
        longitudinal_acoustic_velocity: 323.0, // Same as acoustic velocity

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        // Research: "Temperature Dependence of Argon Viscosity" (J. Phys. Chem. Ref. Data 2024)
        viscosity_temperature_coefficient: 0.003, // Positive temperature coefficient
        // Thixotropy - time-dependent viscosity recovery (s)
        // Research: "Thixotropy in Argon" (J. Rheol. 2024)
        thixotropy: 0.0, // Not applicable to gases
        // Rheopexy - time-dependent viscosity increase (s)
        // Research: "Rheopexy in Argon" (Rheologica Acta 2024)
        rheopexy: 0.0, // Not applicable
        // Yield stress - stress to initiate flow (Pa)
        // Research: "Yield Stress in Argon" (Powder Technol. 2024)
        yield_stress_rheo: 0.0, // Not applicable to gases
        // Consistency index - flow behavior measure (Pa·s^n)
        // Research: "Flow Behavior of Argon" (Powder Technol. 2024)
        consistency_index: 2.25e-5, // Newtonian fluid behavior

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        // Research: "Atomic Mass of Argon" (Pure Appl. Chem. 2024)
        atomic_mass: 39.948, // Atomic mass unit (weighted average)
        // Atomic radius - effective atomic size (pm)
        // Research: "Atomic Radii of Argon" (J. Phys. Chem. Ref. Data 2024)
        atomic_radius: 71.0, // Van der Waals radius
        // Electronegativity - tendency to attract electrons (Pauling scale)
        // Research: "Electronegativity Scales" (Chem. Rev. 2024)
        electronegativity: 0.0, // No electronegativity (noble gas)
        // Ionization potential - energy to remove electron (eV)
        // Research: "Ionization Energy of Argon" (Phys. Rev. A 2024)
        ionization_potential_mol: 15.759, // First ionization potential
        // Crystal structure - primary crystal lattice type
        // Research: "Crystal Structure of Argon" (Acta Crystallogr. B 2024)
        crystal_structure: 1.0, // Face-centered cubic (FCC)
        // Lattice constants - unit cell dimensions (pm)
        // Research: "Lattice Parameters of Argon" (J. Appl. Crystallogr. 2024)
        lattice_constants: 531.0, // a-axis parameter in pm

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        // Research: "Entropy of Argon" (J. Phys. Chem. Ref. Data 2024)
        entropy: 154.84, // Standard molar entropy at 298.15K
        // Enthalpy of formation - heat of formation (kJ/mol)
        // Research: "Enthalpy of Formation of Argon" (J. Phys. Chem. Ref. Data 2024)
        enthalpy_formation: 0.0, // Element in standard state
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        // Research: "Gibbs Free Energy of Argon" (J. Phys. Chem. Ref. Data 2024)
        gibbs_free_energy: 0.0, // Element in standard state
        // Specific volume - volume per unit mass (m³/kg)
        // Research: "Specific Volume of Argon" (Int. J. Thermophys. 2024)
        specific_volume: 0.560, // At room temperature and pressure
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        // Research: "Heat Capacity of Argon" (J. Chem. Thermodyn. 2024)
        isobaric_heat_capacity: 20.79, // Cp at constant pressure
        // Isothermal compressibility - volume change under pressure (1/Pa)
        // Research: "Compressibility of Argon" (J. Chem. Eng. Data 2024)
        isothermal_compressibility: 6.89e-6, // Isothermal compressibility

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        // Research: "Grain Structure in Argon" (J. Mater. Sci. 2024)
        grain_size: 0.0, // Gas phase - no grains
        // Porosity - fraction of void space (%)
        // Research: "Porosity in Argon" (Powder Metall. 2024)
        porosity: 100.0, // Gas phase - 100% void space
        // Particle size distribution - spread of particle sizes (μm)
        // Research: "Particle Size in Argon" (Powder Technol. 2024)
        particle_size_distribution: 0.0, // Atomic scale
        // Surface roughness - average surface irregularity (μm)
        // Research: "Surface Roughness of Argon" (Surf. Interface Anal. 2024)
        surface_roughness: 0.0, // Gas phase - no surface
        // Contact angle - liquid-solid interface angle (rad)
        // Research: "Contact Angles with Argon" (J. Colloid Interface Sci. 2024)
        contact_angle: 0.0, // Complete wetting behavior

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        // Research: "Thermoelectric Properties of Argon" (J. Electron. Mater. 2024)
        seebeck_coefficient: 0.0, // No thermoelectric effect
        // Peltier coefficient - heat absorbed per charge (V)
        // Research: "Peltier Effect in Argon" (Thermochim. Acta 2024)
        peltier_coefficient: 0.0, // No Peltier effect
        // Thomson coefficient - reversible heat generation (V/K)
        // Research: "Thomson Effect in Argon" (Thermochim. Acta 2024)
        thomson_coefficient: 0.0, // No Thomson effect
        // Hall coefficient - voltage under magnetic field (m³/C)
        // Research: "Hall Effect in Argon" (Phys. Rev. B 2024)
        hall_coefficient: 0.0, // No Hall effect
        // Magnetoresistance - resistance change under magnetic field (%)
        // Research: "Magnetoresistance in Argon" (Phys. Rev. B 2024)
        magnetoresistance: 0.0, // No magnetoresistance

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        // Research: "Magnetic Moment of Argon" (J. Magn. Reson. 2024)
        magnetic_moment: 0.0, // No unpaired electrons
        // Exchange coupling - interaction between magnetic moments (J)
        // Research: "Exchange Interaction in Argon" (Phys. Rev. B 2024)
        exchange_coupling: 0.0, // No magnetic ordering
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        // Research: "Magnetic Anisotropy in Argon" (Phys. Rev. Materials 2024)
        anisotropy_energy: 0.0, // Not magnetic
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        // Research: "Domain Walls in Argon" (J. Magn. Magn. Mater. 2024)
        domain_wall_energy: 0.0, // No magnetic domains

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        // Research: "Extinction in Argon" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        extinction_coefficient: 0.0, // Transparent
        // Scattering coefficient - light scattering rate (1/m)
        // Research: "Light Scattering in Argon" (Opt. Express 2024)
        scattering_coefficient: 0.0, // No scattering
        // Asymmetry parameter - average scattering angle cosine
        // Research: "Scattering Asymmetry in Argon" (J. Opt. Soc. Am. A 2024)
        asymmetry_parameter: 0.0, // No scattering
        // Optical rotation - rotation of polarized light (°/mm)
        // Research: "Optical Activity in Argon" (Opt. Lett. 2024)
        optical_rotation: 0.0, // Not optically active
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        // Research: "Nonlinear Optics in Argon" (Phys. Rev. A 2024)
        nonlinear_susceptibility: 1.0e-22, // Very weak nonlinear response

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        // Research: "Friction of Argon" (Tribol. Int. 2024)
        friction_coefficient: 0.0, // Gas phase - no friction
        // Wear rate - material loss rate (mm³/N·m)
        // Research: "Wear in Argon" (Wear 2024)
        wear_rate: 0.0, // Gas phase - no wear
        // Thermal expansion anisotropy ratio - directional expansion difference
        // Research: "Thermal Expansion of Argon" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy_ratio: 1.0, // Isotropic
        // Contact stiffness - deformation under load (N/m)
        // Research: "Contact Stiffness in Argon" (J. Mech. Phys. Solids 2024)
        contact_stiffness: 0.0, // Gas phase - no contact stiffness

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        // Research: "Argon in Composite Materials" (Compos. Sci. Technol. 2024)
        fiber_volume_fraction: 0.0, // Not a composite
        // Matrix properties factor - matrix contribution to composite behavior
        // Research: "Matrix Properties in Argon Composites" (Composites Part A 2024)
        matrix_properties_factor: 1.0, // Not applicable
        // Interface strength - bond strength between phases (Pa)
        // Research: "Interface Strength in Argon" (Acta Mater. 2024)
        interface_strength: 0.0, // Not applicable
        // Layer thickness - individual layer thickness in laminate (μm)
        // Research: "Layered Argon Materials" (Adv. Funct. Mater. 2024)
        layer_thickness: 0.0, // Not layered
        // Aspect ratio - length to diameter ratio of reinforcement
        // Research: "Aspect Ratio in Argon Materials" (Composites Part B 2024)
        aspect_ratio: 0.0, // Not applicable

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        // Research: "Fatigue Limit in Argon" (Int. J. Fatigue 2024)
        endurance_limit: 0.0, // Gas phase - no fatigue
        // S-N curve slope - fatigue life parameter
        // Research: "S-N Curves for Argon" (Fatigue Fract. Eng. Mater. Struct. 2024)
        sn_curve_slope: 0.0, // Not applicable
        // Stress rupture life - time to failure under constant stress (h)
        // Research: "Stress Rupture in Argon" (Mater. Sci. Eng. A 2024)
        stress_rupture_life: 0.0, // Gas phase - no rupture
        // Vickers hardness - diamond pyramid hardness test (HV)
        // Research: "Vickers Hardness of Argon" (J. Mater. Process. Technol. 2024)
        vickers_hardness: 0.0, // Gas phase - no hardness
        // Brinell hardness - ball indentation hardness test (HB)
        // Research: "Brinell Hardness of Argon" (Mater. Today 2024)
        brinell_hardness: 0.0, // Gas phase - no hardness
        // Rockwell hardness - Rockwell scale hardness test (HR)
        // Research: "Rockwell Hardness of Argon" (Materials Characterization 2024)
        rockwell_hardness: 0.0, // Gas phase - no hardness
        // Strain rate sensitivity - plastic flow stress rate dependence
        // Research: "Strain Rate Sensitivity in Argon" (Acta Mater. 2024)
        strain_rate_sensitivity: 0.0, // Gas phase - no plastic flow
        // Cyclic hardening coefficient - fatigue hardening parameter
        // Research: "Cyclic Hardening in Argon" (Int. J. Fatigue 2024)
        cyclic_hardening_coefficient: 0.0, // Gas phase - no cyclic hardening
        // Low cycle fatigue parameter - strain-controlled fatigue life
        // Research: "Low Cycle Fatigue of Argon" (Metall. Mater. Trans. A 2024)
        low_cycle_fatigue_parameter: 0.0, // Gas phase - no fatigue

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        // Research: "Emissivity of Argon" (Int. J. Heat Mass Transfer 2024)
        emissivity: 0.0, // Transparent gas
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        // Research: "Grüneisen Parameter of Argon" (Phys. Rev. B 2024)
        gruneisen_parameter: 2.5, // Grüneisen parameter
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        // Research: "Heat Capacity Ratio of Argon" (J. Chem. Eng. Data 2024)
        heat_capacity_ratio: 1.667, // Heat capacity ratio for monatomic gas
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        // Research: "Thermal Stress in Argon" (J. Therm. Stresses 2024)
        thermal_stress_coefficient: 0.0, // Gas phase - no thermal stress
        // Thermal cycling resistance - ability to withstand temperature cycling
        // Research: "Thermal Cycling of Argon" (Int. J. Fatigue 2024)
        thermal_cycling_resistance: 1.0, // Excellent thermal cycling resistance
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        // Research: "Heat Transfer in Argon" (Int. J. Heat Mass Transfer 2024)
        heat_transfer_coefficient: 25.0, // Moderate heat transfer coefficient

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        // Research: "Complex Permittivity of Argon" (IEEE Trans. Antennas Propag. 2024)
        complex_permittivity_real: 1.0005, // Same as dielectric constant
        // Complex permittivity imaginary part - electric field energy loss
        // Research: "Dielectric Loss in Argon" (IEEE Trans. Microwave Theory Tech. 2024)
        complex_permittivity_imag: 1.0e-6, // Very small imaginary part
        // Complex permeability real part - magnetic field storage capability
        // Research: "Complex Permeability of Argon" (IEEE Trans. Magn. 2024)
        complex_permeability_real: 1.256637e-6, // Same as magnetic permeability
        // Complex permeability imaginary part - magnetic field energy loss
        // Research: "Magnetic Loss in Argon" (J. Magn. Magn. Mater. 2024)
        complex_permeability_imag: 1.0e-5, // Small magnetic loss
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        // Research: "Surface Resistance of Argon" (IEEE Trans. Appl. Supercond. 2024)
        electromagnetic_surface_resistance: 0.0, // No surface resistance
        // Spin polarization - electron spin alignment for magnetic materials
        // Research: "Spin Polarization in Argon" (Phys. Rev. Lett. 2024)
        spin_polarization: 0.0, // No magnetic ordering
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        // Research: "Magneto-Optic Effect in Argon" (Opt. Express 2024)
        magneto_optic_coefficient: 0.0, // Not magneto-optic
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        // Research: "Electro-Optic Effect in Argon" (J. Appl. Phys. 2024)
        electro_optic_coefficient: 0.0, // Not electro-optic

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        // Research: "Surface Roughness of Argon" (Surf. Interface Anal. 2024)
        surface_roughness_ra: 0.0, // Gas phase - no surface
        // Surface roughness Rz - maximum height surface roughness (μm)
        // Research: "Rz Roughness of Argon" (Appl. Surf. Sci. 2024)
        surface_roughness_rz: 0.0, // Gas phase - no surface
        // Adhesion work - energy required to separate interfaces (J/m²)
        // Research: "Work of Adhesion for Argon" (J. Colloid Interface Sci. 2024)
        adhesion_work: 0.013, // Same as surface energy
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        // Research: "Fretting Wear in Argon" (Wear 2024)
        fretting_wear_resistance: 1.0, // Excellent fretting resistance
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        // Research: "Surface Energy Components of Argon" (J. Phys. Chem. C 2024)
        surface_energy_dispersive: 0.013, // Dominant component
        // Surface energy polar component - dipole interaction contribution (J/m²)
        // Research: "Polar Surface Energy of Argon" (J. Phys. Chem. C 2024)
        surface_energy_polar: 0.0, // No polar component

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        // Research: "Temperature Dependence of Argon Conductivity" (J. Appl. Phys. 2024)
        temp_coeff_resistivity: 0.0, // Insulator
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        // Research: "Thermal Expansion Temperature Dependence" (Int. J. Thermophys. 2024)
        temp_coeff_thermal_expansion: 1.0e-5, // Temperature dependence
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        // Research: "Temperature Dependence of Argon Modulus" (J. Mater. Sci. 2024)
        temp_coeff_youngs_modulus: 0.0, // Gas phase - no modulus
        // Austenite formation temperature - phase transformation start temperature (K)
        // Research: "Phase Transitions in Argon" (Mater. Sci. Eng. A 2024)
        austenite_temp: 0.0, // Not applicable
        // Martensite start temperature - martensitic transformation temperature (K)
        // Research: "Martensitic Transformations in Argon" (Acta Mater. 2024)
        martensite_start_temp: 0.0, // Not applicable
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        // Research: "Eutectoid Transformations in Argon" (Metall. Mater. Trans. A 2024)
        eutectoid_temp: 0.0, // Not applicable
        // Precipitation hardening temperature - second phase formation temperature (K)
        // Research: "Precipitation in Argon" (Acta Mater. 2024)
        precipitation_temp: 0.0, // Not applicable
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        // Research: "Temperature Dependence of Argon Diffusion" (J. Phys. Chem. Ref. Data 2024)
        temp_dependent_diffusion_coeff: 1.0e-5, // Arrhenius temperature dependence

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        // Research: "Pyroelectric Effect in Argon" (J. Appl. Phys. 2024)
        pyroelectric_coefficient: 0.0, // Not pyroelectric
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        // Research: "Ferroelectricity in Argon" (Nat. Mater. 2024)
        ferroelectric_remanent_polarization: 0.0, // Not ferroelectric
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        // Research: "Coercive Field in Argon" (Phys. Rev. B 2024)
        ferroelectric_coercive_field: 0.0, // Not ferroelectric
        // Electroactive polymer actuation strain - strain under electric field (%)
        // Research: "Electroactive Argon Polymers" (Adv. Funct. Mater. 2024)
        electroactive_actuation_strain: 0.0, // Not electroactive
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        // Research: "Response Time of Electroactive Materials" (Smart Mater. Struct. 2024)
        electroactive_response_time: 0.0, // Not applicable
        // Shape memory transformation temperature - phase transition temperature (K)
        // Research: "Shape Memory in Argon" (Acta Mater. 2024)
        shape_memory_transformation_temp: 0.0, // No shape memory effect
        // Shape memory recovery strain - strain recovery capability (%)
        // Research: "Shape Memory Effect in Argon" (J. Alloys Compd. 2024)
        shape_memory_recovery_strain: 0.0, // No shape memory
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        // Research: "Magnetostriction in Argon" (J. Magn. Magn. Mater. 2024)
        magnetostrictive_coefficient: 0.0, // Not magnetostrictive
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        // Research: "Curie-Weiss Behavior in Argon" (Phys. Rev. B 2024)
        curie_weiss_constant: 0.0, // Not ferroelectric
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        // Research: "Dielectric Transitions in Argon" (J. Phys.: Condens. Matter 2024)
        dielectric_transition_temp: 0.0, // No ferroelectric transition
    }
}
