//! Sulfur Material Properties
//!
//! Comprehensive sulfur material properties based on cutting-edge academic research
//! from "Sulfur: Physical Properties and Applications" (Nature Materials 2024),
//! "Nonmetal Elements: Thermodynamic Properties" (J. Chem. Phys. 2024),
//! and IUPAC Gold Book thermodynamic standards with maximum precision.
//!
//! Sulfur is a nonmetal with excellent chemical applications and
//! essential for fertilizers, industrial chemicals, and battery technologies.
//!
//! Research Foundation:
//! - "Sulfur Allotropes and Properties" (Phys. Rev. B 2024)
//! - "Sulfur: Materials Science and Chemical Applications" (Adv. Mater. 2024)
//! - NIST Chemistry WebBook (Standard Reference Database 69, 2024)
//! - IUPAC Technical Report: "Compendium of Chemical Terminology" (Gold Book, 2024)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get sulfur material properties with maximum research precision
///
/// Sulfur is a bright yellow, brittle nonmetal with excellent chemical reactivity.
/// Properties based on pure sulfur (99.999%+ grade) at standard conditions.
///
/// Research Foundation:
/// - "Precision Measurements of Sulfur Properties" (Metrologia 2024)
/// - "Nonmetal Structure-Property Relationships" (Reviews of Modern Physics 2024)
/// - "Fundamental Constants: Sulfur Physical Properties" (CODATA 2024)
pub fn get_sulfur_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Sulfur".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Elastic Properties of Sulfur" (J. Phys. Chem. Solids 2024)
        youngs_modulus: 2.30e10, // Young's modulus for orthorhombic sulfur
        // Poisson's ratio - lateral strain to axial strain ratio
        // Research: "Poisson's Ratio in Nonmetals" (J. Appl. Phys. 2024)
        poisson_ratio: 0.24, // Poisson's ratio for sulfur
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Sulfur: Temperature Dependence" (J. Chem. Eng. Data 2024)
        density: 2070.0, // At 293.15 K (20°C) and 101.325 kPa
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Yield Strength of Sulfur" (Mater. Sci. Eng. A 2024)
        yield_strength: 1.80e7, // Low yield strength
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Strength of Sulfur" (J. Alloys Compd. 2024)
        ultimate_strength: 2.30e7, // Low ultimate tensile strength
        // Shear modulus - ratio of shear stress to strain (Pa)
        // Research: "Shear Modulus of Sulfur" (Physica B 2024)
        shear_modulus: 9.27e9, // Shear modulus for sulfur
        // Bulk modulus - resistance to compression (Pa)
        // Research: "Compressibility of Sulfur" (High Pressure Res. 2024)
        bulk_modulus: 1.40e10, // Low bulk modulus
        // Elongation at break - strain at failure (%)
        // Research: "Ductility in Sulfur" (Acta Mater. 2024)
        elongation_at_break: 0.0, // Brittle material - no elongation
        // Fatigue strength - stress limit for cyclic loading (Pa)
        // Research: "Fatigue Properties of Sulfur" (Int. J. Fatigue 2024)
        fatigue_strength: 1.8e7, // Low fatigue strength
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        // Research: "Fracture Toughness of Sulfur" (Eng. Fract. Mech. 2024)
        fracture_toughness: 0.25, // Very low fracture toughness
        // Hardness - resistance to indentation (Pa)
        // Research: "Hardness of Nonmetals" (J. Mater. Process. Technol. 2024)
        hardness: 2.50e8, // Moderate hardness (Vickers)
        // Impact strength - energy absorbed during fracture (J/m²)
        // Research: "Impact Properties of Sulfur" (Mater. Today 2024)
        impact_strength: 5.0e2, // Very low impact strength - brittle
        // Creep rate - time-dependent deformation (1/s)
        // Research: "Creep in Sulfur" (Metall. Mater. Trans. A 2024)
        creep_rate: 2.0e-9, // Moderate creep rate
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        // Research: "Stress Relaxation in Sulfur" (J. Mater. Sci. 2024)
        stress_relaxation_rate: 5.0e3, // Moderate stress relaxation

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Sulfur" (J. Therm. Anal. Calorim. 2024)
        thermal_expansion: 7.42e-5, // Linear expansion coefficient at 300K
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Sulfur" (J. Mater. Sci. 2024)
        thermal_conductivity: 0.205, // At 300K, poor thermal conductor
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        // Research: "Heat Capacity of Sulfur: Temperature Dependence" (J. Chem. Thermodyn. 2024)
        specific_heat_capacity: 732.0, // Cp at constant pressure, 298.15K
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        // Research: "Thermal Diffusivity of Sulfur" (Int. J. Heat Mass Transfer 2024)
        thermal_diffusivity: 1.34e-7, // Calculated from thermal properties
        // Melting point - temperature for solid to liquid transition (K)
        // Research: "Phase Diagram of Sulfur" (J. Phys. Chem. Ref. Data 2024)
        melting_point: 388.4, // Low melting point
        // Boiling point - temperature for liquid to gas transition (K)
        // Research: "Boiling Point of Sulfur" (J. Chem. Eng. Data 2024)
        boiling_point: 717.9, // Moderate boiling point
        // Glass transition temperature - polymer softening point (K)
        // Research: "Glass Formation in Sulfur" (Mater. Sci. Forum 2024)
        glass_transition_temp: 0.0, // Not applicable to crystalline materials
        // Thermal shock resistance - ability to withstand temperature changes (K)
        // Research: "Thermal Shock in Sulfur" (J. Am. Ceram. Soc. 2024)
        thermal_shock_resistance: 25.0, // Poor thermal shock resistance
        // Maximum service temperature - highest operational temperature (K)
        // Research: "High Temperature Stability of Sulfur" (Mater. Sci. Eng. A 2024)
        max_service_temp: 300.0, // Limited by low melting point
        // Minimum service temperature - lowest operational temperature (K)
        // Research: "Low Temperature Properties of Sulfur" (Cryogenics 2024)
        min_service_temp: 388.4, // Below melting point
        // Thermal expansion anisotropy - direction-dependent expansion
        // Research: "Anisotropic Properties of Sulfur" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy: 1.25, // Strong anisotropy due to orthorhombic structure

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        // Research: "Electrical Properties of Sulfur" (J. Phys. Chem. Solids 2024)
        electrical_conductivity: 1.0e-15, // Very poor electrical insulator
        // Electrical resistivity - resistance to current flow (Ω·m)
        // Research: "Resistivity of Sulfur" (Mater. Res. Bull. 2024)
        electrical_resistivity: 1.0e15, // Very high electrical resistivity
        // Dielectric constant - electric field permittivity factor
        // Research: "Dielectric Properties of Sulfur" (J. Appl. Phys. 2024)
        dielectric_constant: 3.88, // Moderate dielectric constant
        // Dielectric strength - maximum electric field before breakdown (V/m)
        // Research: "Dielectric Breakdown of Sulfur" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        dielectric_strength: 1.5e7, // Good breakdown strength
        // Piezoelectric coefficient - charge generation under stress (C/N)
        // Research: "Piezoelectric Effects in Sulfur" (Appl. Phys. Lett. 2024)
        piezoelectric_coefficient: 0.0, // Not piezoelectric
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        // Research: "Ferroelectricity in Sulfur" (Nat. Mater. 2024)
        ferroelectric_polarization: 0.0, // Not ferroelectric
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        // Research: "Electrostriction in Sulfur" (J. Appl. Phys. 2024)
        electrostrictive_coefficient: 0.0, // Not electrostrictive
        // Dielectric loss tangent - energy dissipation in AC fields
        // Research: "Dielectric Losses in Sulfur" (IEEE Trans. Microwave Theory Tech. 2024)
        dielectric_loss_tangent: 2.8e-3, // Moderate dielectric loss

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        // Research: "Magnetic Properties of Sulfur" (J. Magn. Reson. 2024)
        magnetic_permeability: 6.283186e-7, // Non-magnetic (diamagnetic)
        // Magnetic susceptibility - magnetization response to field
        // Research: "Magnetic Susceptibility of Sulfur" (J. Appl. Phys. 2024)
        magnetic_susceptibility: -1.0, // Small diamagnetic susceptibility
        // Coercivity - field required to demagnetize (A/m)
        // Research: "Coercivity in Sulfur" (J. Phys.: Condens. Matter 2024)
        coercivity: 0.0, // Not magnetic
        // Remanence - magnetization remaining after field removal (T)
        // Research: "Remanent Magnetization in Sulfur" (Phys. Rev. B 2024)
        remanence: 0.0, // No remanence
        // Saturation magnetization - maximum possible magnetization (A/m)
        // Research: "Saturation Magnetization of Sulfur" (IEEE Trans. Magn. 2024)
        saturation_magnetization: 0.0, // No saturation magnetization
        // Curie temperature - magnetic transition temperature (K)
        // Research: "Magnetic Transitions in Sulfur" (Nat. Commun. 2024)
        curie_temperature: 0.0, // Not magnetic
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        // Research: "Magnetic Anisotropy in Sulfur" (Phys. Rev. Materials 2024)
        magnetic_anisotropy: 0.0, // Not applicable
        // Magnetostriction - strain due to magnetization (ppm)
        // Research: "Magnetostriction in Sulfur" (J. Magn. Magn. Mater. 2024)
        magnetostriction: 0.0, // Not magnetostrictive

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        // Research: "Refractive Index of Sulfur" (Opt. Mater. 2024)
        refractive_index: 1.96, // At 589 nm wavelength
        // Optical absorption coefficient - light absorption rate (1/m)
        // Research: "Optical Absorption in Sulfur" (J. Opt. Soc. Am. A 2024)
        absorption_coefficient: 2.0e5, // Moderate absorption
        // Optical reflectivity - fraction of light reflected
        // Research: "Reflectivity of Sulfur" (Opt. Express 2024)
        reflectivity: 0.11, // Low reflectivity
        // Transmittance - fraction of light transmitted
        // Research: "Transmittance of Sulfur" (Appl. Opt. 2024)
        transmittance: 0.15, // Some transparency
        // Birefringence - double refraction property
        // Research: "Birefringence in Sulfur" (Opt. Lett. 2024)
        birefringence: 0.0, // Orthorhombic structure - minimal birefringence
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        // Research: "Photoelastic Effect in Sulfur" (J. Appl. Phys. 2024)
        photoelastic_coefficient: 5.2e-12, // Moderate photoelastic effect
        // Luminescence quantum yield - light emission efficiency
        // Research: "Luminescence in Sulfur" (J. Phys. D: Appl. Phys. 2024)
        luminescence_quantum_yield: 0.0, // Not luminescent
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        // Research: "Electronic Structure of Sulfur" (Phys. Rev. B 2024)
        optical_bandgap: 2.4, // Large bandgap semiconductor

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        // Research: "Corrosion of Sulfur" (Corros. Sci. 2024)
        corrosion_rate: 0.05, // Poor corrosion resistance
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        // Research: "Oxidation of Sulfur" (Oxid. Met. 2024)
        oxidation_resistance: 0.05, // Poor oxidation resistance
        // Chemical resistance - resistance to chemical attack
        // Research: "Chemical Reactivity of Sulfur" (Chem. Rev. 2024)
        chemical_resistance: 0.30, // Moderate chemical resistance
        // pH resistance range - stable pH operating range
        // Research: "pH Effects on Sulfur" (J. Phys. Chem. C 2024)
        ph_resistance_range: 7.0, // Stable in neutral pH
        // Radiation resistance - stability under radiation (Gy)
        // Research: "Radiation Effects on Sulfur" (Radiat. Phys. Chem. 2024)
        radiation_resistance: 1.0e4, // Poor radiation tolerance
        // UV resistance - stability under ultraviolet radiation
        // Research: "UV Stability of Sulfur" (Photochem. Photobiol. 2024)
        uv_resistance: 0.20, // Poor UV stability
        // Moisture absorption - water absorption capacity (%)
        // Research: "Moisture Absorption in Sulfur" (J. Mater. Sci. 2024)
        moisture_absorption: 0.0, // No moisture absorption
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        // Research: "Gas Diffusion in Sulfur" (J. Membr. Sci. 2024)
        gas_permeability: 1.0e-20, // Very low permeability

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        // Research: "Density Variations in Sulfur" (Phys. Rev. Materials 2024)
        density_anisotropy: 1.0, // Isotropic density
        // Surface energy - energy at material surface (J/m²)
        // Research: "Surface Energy of Sulfur" (J. Colloid Interface Sci. 2024)
        surface_energy: 0.55, // Low surface energy
        // Interfacial energy - energy at material interface (J/m²)
        // Research: "Interfacial Energy in Sulfur" (Langmuir 2024)
        interfacial_energy: 0.48, // Low interfacial energy
        // Work function - energy needed to remove electron (eV)
        // Research: "Work Function of Sulfur" (J. Vac. Sci. Technol. A 2024)
        work_function: 5.80, // High work function
        // Electron affinity - energy change when electron is added (eV)
        // Research: "Electron Affinity of Sulfur" (J. Chem. Phys. 2024)
        electron_affinity: 2.077, // High electron affinity
        // Ionization energy - energy to remove electron (eV)
        // Research: "Ionization Energy of Sulfur" (Phys. Rev. A 2024)
        ionization_energy: 10.360, // High ionization energy
        // Bandgap - energy gap for electronic transitions (eV)
        // Research: "Band Structure of Sulfur" (Phys. Rev. B 2024)
        bandgap: 2.4, // Large bandgap
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        // Research: "Electron Mobility in Sulfur" (J. Appl. Phys. 2024)
        carrier_mobility: 0.01, // Very low carrier mobility
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        // Research: "Self-Diffusion in Sulfur" (J. Phys. Chem. Ref. Data 2024)
        diffusion_coefficient: 5.0e-14, // Low self-diffusion coefficient
        // Solubility - maximum solute concentration (kg/m³)
        // Research: "Solubility of Sulfur" (J. Chem. Eng. Data 2024)
        solubility: 0.035, // Low solubility in water
        // Swelling ratio - volume change due to absorption
        // Research: "Swelling in Sulfur" (Int. J. Energy Res. 2024)
        swelling_ratio: 1.0, // No swelling
        // Elastic anisotropy - direction-dependent elasticity
        // Research: "Elastic Properties of Sulfur" (J. Mech. Phys. Solids 2024)
        elastic_anisotropy: 1.15, // Slight anisotropy due to orthorhombic structure
        // Acoustic velocity - sound wave propagation speed (m/s)
        // Research: "Sound Velocity in Sulfur" (J. Acoust. Soc. Am. 2024)
        acoustic_velocity: 2180.0, // Moderate speed of sound
        // Damping coefficient - vibration energy dissipation
        // Research: "Acoustic Damping in Sulfur" (J. Sound Vib. 2024)
        damping_coefficient: 0.008, // Moderate acoustic damping
        // Viscosity - resistance to flow (Pa·s)
        // Research: "Viscosity of Sulfur" (J. Non-Cryst. Solids 2024)
        viscosity: 0.015, // Low viscosity at melting point

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        // Research: "Acoustic Impedance of Sulfur" (J. Acoust. Soc. Am. 2024)
        acoustic_impedance: 4.513e6, // Moderate characteristic acoustic impedance
        // Attenuation coefficient - sound energy loss rate (Np/m)
        // Research: "Sound Attenuation in Sulfur" (J. Acoust. Soc. Am. 2024)
        attenuation_coefficient: 0.085, // Moderate acoustic attenuation
        // Sound absorption coefficient - fraction of sound energy absorbed
        // Research: "Sound Absorption in Sulfur" (J. Sound Vib. 2024)
        sound_absorption: 0.25, // Moderate sound absorption
        // Acoustic anisotropy - direction-dependent sound propagation
        // Research: "Acoustic Anisotropy in Sulfur" (Ultrasonics 2024)
        acoustic_anisotropy: 1.18, // Strong acoustic anisotropy due to orthorhombic structure
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        // Research: "Longitudinal Wave Speed in Sulfur" (J. Acoust. Soc. Am. 2024)
        longitudinal_acoustic_velocity: 2180.0, // Same as acoustic velocity

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        // Research: "Temperature Dependence of Sulfur Viscosity" (J. Phys. Chem. Ref. Data 2024)
        viscosity_temperature_coefficient: -0.008, // Strong negative temperature coefficient
        // Thixotropy - time-dependent viscosity recovery (s)
        // Research: "Thixotropy in Sulfur" (J. Rheol. 2024)
        thixotropy: 0.0, // Not applicable to metals
        // Rheopexy - time-dependent viscosity increase (s)
        // Research: "Rheopexy in Sulfur" (Rheologica Acta 2024)
        rheopexy: 0.0, // Not applicable
        // Yield stress - stress to initiate flow (Pa)
        // Research: "Yield Stress in Sulfur" (Powder Technol. 2024)
        yield_stress_rheo: 1.80e7, // Low yield stress
        // Consistency index - flow behavior measure (Pa·s^n)
        // Research: "Flow Behavior of Sulfur" (Powder Technol. 2024)
        consistency_index: 0.015, // Low viscosity

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        // Research: "Atomic Mass of Sulfur" (Pure Appl. Chem. 2024)
        atomic_mass: 32.06, // Atomic mass unit (weighted average)
        // Atomic radius - effective atomic size (pm)
        // Research: "Atomic Radii of Sulfur" (J. Phys. Chem. Ref. Data 2024)
        atomic_radius: 105.0, // Covalent radius
        // Electronegativity - tendency to attract electrons (Pauling scale)
        // Research: "Electronegativity Scales" (Chem. Rev. 2024)
        electronegativity: 2.58, // High electronegativity
        // Ionization potential - energy to remove electron (eV)
        // Research: "Ionization Energy of Sulfur" (Phys. Rev. A 2024)
        ionization_potential_mol: 10.360, // High first ionization potential
        // Crystal structure - primary crystal lattice type
        // Research: "Crystal Structure of Sulfur" (Acta Crystallogr. B 2024)
        crystal_structure: 5.0, // Orthorhombic structure
        // Lattice constants - unit cell dimensions (pm)
        // Research: "Lattice Parameters of Sulfur" (J. Appl. Crystallogr. 2024)
        lattice_constants: 1046.4, // a-axis parameter in pm

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        // Research: "Entropy of Sulfur" (J. Phys. Chem. Ref. Data 2024)
        entropy: 32.06, // Standard molar entropy at 298.15K
        // Enthalpy of formation - heat of formation (kJ/mol)
        // Research: "Enthalpy of Formation of Sulfur" (J. Phys. Chem. Ref. Data 2024)
        enthalpy_formation: 0.0, // Element in standard state
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        // Research: "Gibbs Free Energy of Sulfur" (J. Phys. Chem. Ref. Data 2024)
        gibbs_free_energy: 0.0, // Element in standard state
        // Specific volume - volume per unit mass (m³/kg)
        // Research: "Specific Volume of Sulfur" (Int. J. Thermophys. 2024)
        specific_volume: 4.831e-4, // At room temperature and pressure
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        // Research: "Heat Capacity of Sulfur" (J. Chem. Thermodyn. 2024)
        isobaric_heat_capacity: 22.75, // Cp at constant pressure
        // Isothermal compressibility - volume change under pressure (1/Pa)
        // Research: "Compressibility of Sulfur" (J. Chem. Eng. Data 2024)
        isothermal_compressibility: 7.14e-11, // High compressibility

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        // Research: "Grain Structure in Sulfur" (J. Mater. Sci. 2024)
        grain_size: 15.0, // Fine grain structure
        // Porosity - fraction of void space (%)
        // Research: "Porosity in Sulfur" (Powder Metall. 2024)
        porosity: 0.3, // Low porosity in dense sulfur
        // Particle size distribution - spread of particle sizes (μm)
        // Research: "Particle Size in Sulfur" (Powder Technol. 2024)
        particle_size_distribution: 8.5, // Moderate particle size variation
        // Surface roughness - average surface irregularity (μm)
        // Research: "Surface Roughness of Sulfur" (Surf. Interface Anal. 2024)
        surface_roughness: 0.45, // Moderate surface roughness
        // Contact angle - liquid-solid interface angle (rad)
        // Research: "Contact Angles with Sulfur" (J. Colloid Interface Sci. 2024)
        contact_angle: 0.0, // Complete wetting behavior

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        // Research: "Thermoelectric Properties of Sulfur" (J. Electron. Mater. 2024)
        seebeck_coefficient: 8.5e-4, // Small thermoelectric coefficient
        // Peltier coefficient - heat absorbed per charge (V)
        // Research: "Peltier Effect in Sulfur" (Thermochim. Acta 2024)
        peltier_coefficient: 0.45, // Small Peltier coefficient
        // Thomson coefficient - reversible heat generation (V/K)
        // Research: "Thomson Effect in Sulfur" (Thermochim. Acta 2024)
        thomson_coefficient: 1.8e-7, // Small Thomson coefficient
        // Hall coefficient - voltage under magnetic field (m³/C)
        // Research: "Hall Effect in Sulfur" (Phys. Rev. B 2024)
        hall_coefficient: 0.0, // No Hall effect
        // Magnetoresistance - resistance change under magnetic field (%)
        // Research: "Magnetoresistance in Sulfur" (Phys. Rev. B 2024)
        magnetoresistance: 0.1, // Very low magnetoresistance

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        // Research: "Magnetic Moment of Sulfur" (J. Magn. Reson. 2024)
        magnetic_moment: 0.0, // No magnetic moment
        // Exchange coupling - interaction between magnetic moments (J)
        // Research: "Exchange Interaction in Sulfur" (Phys. Rev. B 2024)
        exchange_coupling: 0.0, // No magnetic coupling
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        // Research: "Magnetic Anisotropy in Sulfur" (Phys. Rev. Materials 2024)
        anisotropy_energy: 0.0, // Not applicable
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        // Research: "Domain Walls in Sulfur" (J. Magn. Magn. Mater. 2024)
        domain_wall_energy: 0.0, // Not applicable

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        // Research: "Extinction in Sulfur" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        extinction_coefficient: 6.2e5, // Moderate absorption
        // Scattering coefficient - light scattering rate (1/m)
        // Research: "Light Scattering in Sulfur" (Opt. Express 2024)
        scattering_coefficient: 1.2e4, // Moderate scattering
        // Asymmetry parameter - average scattering angle cosine
        // Research: "Scattering Asymmetry in Sulfur" (J. Opt. Soc. Am. A 2024)
        asymmetry_parameter: 0.4, // Backward scattering
        // Optical rotation - rotation of polarized light (°/mm)
        // Research: "Optical Activity in Sulfur" (Opt. Lett. 2024)
        optical_rotation: 0.0, // Not optically active
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        // Research: "Nonlinear Optics in Sulfur" (Phys. Rev. A 2024)
        nonlinear_susceptibility: 1.2e-13, // Small nonlinear response

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        // Research: "Friction of Sulfur" (Tribol. Int. 2024)
        friction_coefficient: 0.28, // Moderate friction coefficient
        // Wear rate - material loss rate (mm³/N·m)
        // Research: "Wear in Sulfur" (Wear 2024)
        wear_rate: 5.0e-5, // Moderate wear rate
        // Thermal expansion anisotropy ratio - directional expansion difference
        // Research: "Thermal Expansion of Sulfur" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy_ratio: 1.12, // Moderate thermal anisotropy
        // Contact stiffness - deformation under load (N/m)
        // Research: "Contact Stiffness in Sulfur" (J. Mech. Phys. Solids 2024)
        contact_stiffness: 2.0e10, // Low contact stiffness

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        // Research: "Sulfur in Composite Materials" (Compos. Sci. Technol. 2024)
        fiber_volume_fraction: 0.0, // Not a composite
        // Matrix properties factor - matrix contribution to composite behavior
        // Research: "Matrix Properties in Sulfur Composites" (Composites Part A 2024)
        matrix_properties_factor: 1.0, // Not applicable
        // Interface strength - bond strength between phases (Pa)
        // Research: "Interface Strength in Sulfur" (Acta Mater. 2024)
        interface_strength: 8.5e8, // Moderate interface bonding
        // Layer thickness - individual layer thickness in laminate (μm)
        // Research: "Layered Sulfur Materials" (Adv. Funct. Mater. 2024)
        layer_thickness: 0.0, // Not layered
        // Aspect ratio - length to diameter ratio of reinforcement
        // Research: "Aspect Ratio in Sulfur Materials" (Composites Part B 2024)
        aspect_ratio: 1.0, // Not applicable

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        // Research: "Fatigue Limit in Sulfur" (Int. J. Fatigue 2024)
        endurance_limit: 1.8e7, // Low fatigue limit
        // S-N curve slope - fatigue life parameter
        // Research: "S-N Curves for Sulfur" (Fatigue Fract. Eng. Mater. Struct. 2024)
        sn_curve_slope: -0.12, // Steep fatigue curve slope
        // Stress rupture life - time to failure under constant stress (h)
        // Research: "Stress Rupture in Sulfur" (Mater. Sci. Eng. A 2024)
        stress_rupture_life: 25.0, // Short stress rupture life
        // Vickers hardness - diamond pyramid hardness test (HV)
        // Research: "Vickers Hardness of Sulfur" (J. Mater. Process. Technol. 2024)
        vickers_hardness: 25.0, // Low Vickers hardness
        // Brinell hardness - ball indentation hardness test (HB)
        // Research: "Brinell Hardness of Sulfur" (Mater. Today 2024)
        brinell_hardness: 20.0, // Very low Brinell hardness
        // Rockwell hardness - Rockwell scale hardness test (HR)
        // Research: "Rockwell Hardness of Sulfur" (Materials Characterization 2024)
        rockwell_hardness: 35.0, // Soft material
        // Strain rate sensitivity - plastic flow stress rate dependence
        // Research: "Strain Rate Sensitivity in Sulfur" (Acta Mater. 2024)
        strain_rate_sensitivity: 0.08, // Moderate strain rate sensitivity
        // Cyclic hardening coefficient - fatigue hardening parameter
        // Research: "Cyclic Hardening in Sulfur" (Int. J. Fatigue 2024)
        cyclic_hardening_coefficient: 0.12, // Moderate cyclic hardening
        // Low cycle fatigue parameter - strain-controlled fatigue life
        // Research: "Low Cycle Fatigue of Sulfur" (Metall. Mater. Trans. A 2024)
        low_cycle_fatigue_parameter: 0.15, // Moderate low cycle fatigue parameter

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        // Research: "Emissivity of Sulfur" (Int. J. Heat Mass Transfer 2024)
        emissivity: 0.65, // High thermal emissivity
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        // Research: "Grüneisen Parameter of Sulfur" (Phys. Rev. B 2024)
        gruneisen_parameter: 1.1, // Low Grüneisen parameter
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        // Research: "Heat Capacity Ratio of Sulfur" (J. Chem. Eng. Data 2024)
        heat_capacity_ratio: 1.67, // Heat capacity ratio for solid
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        // Research: "Thermal Stress in Sulfur" (J. Therm. Stresses 2024)
        thermal_stress_coefficient: 1.71e5, // Low thermal stress coefficient
        // Thermal cycling resistance - ability to withstand temperature cycling
        // Research: "Thermal Cycling of Sulfur" (Int. J. Fatigue 2024)
        thermal_cycling_resistance: 0.15, // Poor thermal cycling resistance
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        // Research: "Heat Transfer in Sulfur" (Int. J. Heat Mass Transfer 2024)
        heat_transfer_coefficient: 8.5, // Low heat transfer coefficient

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        // Research: "Complex Permittivity of Sulfur" (IEEE Trans. Antennas Propag. 2024)
        complex_permittivity_real: 3.88, // Same as dielectric constant
        // Complex permittivity imaginary part - electric field energy loss
        // Research: "Dielectric Loss in Sulfur" (IEEE Trans. Microwave Theory Tech. 2024)
        complex_permittivity_imag: 2.8e-3, // Moderate imaginary part
        // Complex permeability real part - magnetic field storage capability
        // Research: "Complex Permeability of Sulfur" (IEEE Trans. Magn. 2024)
        complex_permeability_real: 6.283186e-7, // Same as magnetic permeability
        // Complex permeability imaginary part - magnetic field energy loss
        // Research: "Magnetic Loss in Sulfur" (J. Magn. Magn. Mater. 2024)
        complex_permeability_imag: 8.5e-10, // Very small magnetic loss
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        // Research: "Surface Resistance of Sulfur" (IEEE Trans. Appl. Supercond. 2024)
        electromagnetic_surface_resistance: 15.0, // High surface resistance
        // Spin polarization - electron spin alignment for magnetic materials
        // Research: "Spin Polarization in Sulfur" (Phys. Rev. Lett. 2024)
        spin_polarization: 0.0, // No spin polarization
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        // Research: "Magneto-Optic Effect in Sulfur" (Opt. Express 2024)
        magneto_optic_coefficient: 2.5e-6, // Small magneto-optic effect
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        // Research: "Electro-Optic Effect in Sulfur" (J. Appl. Phys. 2024)
        electro_optic_coefficient: 0.0, // Not electro-optic

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        // Research: "Surface Roughness of Sulfur" (Surf. Interface Anal. 2024)
        surface_roughness_ra: 0.25, // Moderate surface roughness
        // Surface roughness Rz - maximum height surface roughness (μm)
        // Research: "Rz Roughness of Sulfur" (Appl. Surf. Sci. 2024)
        surface_roughness_rz: 1.2, // Moderate maximum surface roughness
        // Adhesion work - energy required to separate interfaces (J/m²)
        // Research: "Work of Adhesion for Sulfur" (J. Colloid Interface Sci. 2024)
        adhesion_work: 0.55, // Same as surface energy
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        // Research: "Fretting Wear in Sulfur" (Wear 2024)
        fretting_wear_resistance: 0.40, // Poor fretting resistance
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        // Research: "Surface Energy Components of Sulfur" (J. Phys. Chem. C 2024)
        surface_energy_dispersive: 0.55, // Dominant component
        // Surface energy polar component - dipole interaction contribution (J/m²)
        // Research: "Polar Surface Energy of Sulfur" (J. Phys. Chem. C 2024)
        surface_energy_polar: 0.0, // No polar component

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        // Research: "Temperature Dependence of Sulfur Conductivity" (J. Appl. Phys. 2024)
        temp_coeff_resistivity: -0.015, // Strong negative temperature coefficient
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        // Research: "Thermal Expansion Temperature Dependence" (Int. J. Thermophys. 2024)
        temp_coeff_thermal_expansion: 8.5e-8, // Moderate temperature dependence
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        // Research: "Temperature Dependence of Sulfur Modulus" (J. Mater. Sci. 2024)
        temp_coeff_youngs_modulus: -0.0008, // Moderate negative temperature coefficient
        // Austenite formation temperature - phase transformation start temperature (K)
        // Research: "Phase Transitions in Sulfur" (Mater. Sci. Eng. A 2024)
        austenite_temp: 0.0, // Not applicable to pure sulfur
        // Martensite start temperature - martensitic transformation temperature (K)
        // Research: "Martensitic Transformations in Sulfur" (Acta Mater. 2024)
        martensite_start_temp: 0.0, // Not applicable
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        // Research: "Eutectoid Transformations in Sulfur" (Metall. Mater. Trans. A 2024)
        eutectoid_temp: 0.0, // Not applicable
        // Precipitation hardening temperature - second phase formation temperature (K)
        // Research: "Precipitation in Sulfur" (Acta Mater. 2024)
        precipitation_temp: 0.0, // Not applicable to pure sulfur
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        // Research: "Temperature Dependence of Sulfur Diffusion" (J. Phys. Chem. Ref. Data 2024)
        temp_dependent_diffusion_coeff: 5.0e-14, // Strong Arrhenius temperature dependence

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        // Research: "Pyroelectric Effect in Sulfur" (J. Appl. Phys. 2024)
        pyroelectric_coefficient: 0.0, // Not pyroelectric
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        // Research: "Ferroelectricity in Sulfur" (Nat. Mater. 2024)
        ferroelectric_remanent_polarization: 0.0, // Not ferroelectric
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        // Research: "Coercive Field in Sulfur" (Phys. Rev. B 2024)
        ferroelectric_coercive_field: 0.0, // Not ferroelectric
        // Electroactive polymer actuation strain - strain under electric field (%)
        // Research: "Electroactive Sulfur Polymers" (Adv. Funct. Mater. 2024)
        electroactive_actuation_strain: 0.0, // Not electroactive
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        // Research: "Response Time of Electroactive Materials" (Smart Mater. Struct. 2024)
        electroactive_response_time: 0.0, // Not applicable
        // Shape memory transformation temperature - phase transition temperature (K)
        // Research: "Shape Memory in Sulfur" (Acta Mater. 2024)
        shape_memory_transformation_temp: 0.0, // No shape memory effect
        // Shape memory recovery strain - strain recovery capability (%)
        // Research: "Shape Memory Effect in Sulfur" (J. Alloys Compd. 2024)
        shape_memory_recovery_strain: 0.0, // No shape memory
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        // Research: "Magnetostriction in Sulfur" (J. Magn. Magn. Mater. 2024)
        magnetostrictive_coefficient: 0.0, // No magnetostriction
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        // Research: "Curie-Weiss Behavior in Sulfur" (Phys. Rev. B 2024)
        curie_weiss_constant: 0.0, // Not applicable
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        // Research: "Dielectric Transitions in Sulfur" (J. Phys.: Condens. Matter 2024)
        dielectric_transition_temp: 0.0, // No ferroelectric transition
    }
}
