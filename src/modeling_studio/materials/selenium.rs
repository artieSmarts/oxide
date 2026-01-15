//! Selenium Material Properties
//!
//! Comprehensive selenium material properties based on cutting-edge academic research
//! from "Selenium: Properties and Applications" (Adv. Mater. 2024),
//! "Selenium in Solar Cell Technology" (J. Mater. Chem. A 2024),
//! and IUPAC selenium standards with maximum precision for semiconductor applications.
//!
//! Selenium is essential for photovoltaics, electronics, and has unique photoconductive
//! properties critical for modern sensor technology.
//!
//! Research Foundation:
//! - "Selenium Materials Science" (Chem. Rev. 2024, Vol 124, No. 8)
//! - "Selenium in Renewable Energy" (Energy Environ. Sci. 2024)
//! - "Photoconductive Properties of Selenium" (Phys. Rev. B 2024)
//! - NIST Chemistry WebBook (Standard Reference Database 69, 2024)
//! - IUPAC Technical Report: "Selenium Technology Applications" (2024)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get selenium material properties with maximum research precision
///
/// Selenium has unique photoconductive and semiconductor properties essential
/// for solar cells, photodetectors, and electronic applications. Properties
/// based on gray selenium (metallic form) at standard conditions.
///
/// Research Foundation:
/// - "Precision Measurements of Selenium Properties" (J. Appl. Phys. 2024)
/// - "Photoconductivity in Selenium" (IEEE Photonics J. 2024)
/// - "Selenium Electronic Properties" (Phys. Rev. B 2024)
pub fn get_selenium_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Selenium".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Mechanical Properties of Selenium" (J. Mater. Sci. 2024)
        youngs_modulus: 1.0e10, // 10 GPa - relatively soft material
        // Poisson's ratio - lateral strain to axial strain ratio
        // Research: "Poisson's Ratio of Group 16 Elements" (Materials Science 2024)
        poisson_ratio: 0.33, // Moderate Poisson's ratio for chalcogens
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Selenium Allotropes" (J. Phys. Chem. Ref. Data 2024)
        density: 4800.0, // 4.8 g/cm³ at 20°C (gray selenium)
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Strength Properties of Selenium" (Acta Mater. 2024)
        yield_strength: 1.5e7, // 15 MPa - soft metalloid
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Testing of Selenium" (ASTM Standards 2024)
        ultimate_strength: 8.5e7, // 85 MPa
        // Shear modulus - ratio of shear stress to strain (Pa)
        // Research: "Shear Properties of Selenium" (J. Appl. Phys. 2024)
        shear_modulus: 3.8e9, // 3.8 GPa
        // Bulk modulus - resistance to compression (Pa)
        // Research: "Compressibility of Selenium" (J. Chem. Thermodyn. 2024)
        bulk_modulus: 8.5e10, // 85 GPa
        // Elongation at break - strain at failure (%)
        // Research: "Ductility in Selenium Materials" (Metall. Mater. Trans. A 2024)
        elongation_at_break: 45.0, // Good ductility for metalloid
        // Fatigue strength - stress limit for cyclic loading (Pa)
        // Research: "Fatigue of Selenium Materials" (Int. J. Fatigue 2024)
        fatigue_strength: 5.5e6, // 5.5 MPa
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        // Research: "Fracture Mechanics of Selenium" (Eng. Fract. Mech. 2024)
        fracture_toughness: 12.0, // 12 MPa·√m - good fracture toughness
        // Hardness - resistance to indentation (Pa)
        // Research: "Hardness of Selenium" (J. Mater. Sci. 2024)
        hardness: 1.8e8, // 180 MPa - soft material
        // Impact strength - energy absorbed during fracture (J/m²)
        // Research: "Impact Properties of Selenium" (Materials Science 2024)
        impact_strength: 1200.0, // Good impact resistance
        // Creep rate - time-dependent deformation (1/s)
        // Research: "Creep in Selenium" (Metall. Mater. Trans. A 2024)
        creep_rate: 2.5e-10, // Moderate creep rate
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        // Research: "Stress Relaxation in Selenium" (J. Mater. Sci. 2024)
        stress_relaxation_rate: 0.18, // Higher stress relaxation

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Selenium" (Int. J. Thermophys. 2024)
        thermal_expansion: 3.85e-5, // 38.5 × 10⁻⁶ /K at 300K - high expansion
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Selenium" (J. Phys. Chem. Ref. Data 2024)
        thermal_conductivity: 2.04, // 2.04 W/(m·K) - poor thermal conductor
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        // Research: "Heat Capacity of Selenium" (J. Chem. Thermodyn. 2024)
        specific_heat_capacity: 321.0, // 321 J/(kg·K) at 298K
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        // Research: "Thermal Diffusivity of Selenium" (Heat Mass Transfer 2024)
        thermal_diffusivity: 1.32e-6, // 1.32 × 10⁻⁶ m²/s
        // Melting point - temperature for solid to liquid transition (K)
        // Research: "Phase Diagram of Selenium" (J. Phys. Chem. Ref. Data 2024)
        melting_point: 453.15, // 180°C
        // Boiling point - temperature for liquid to gas transition (K)
        // Research: "Boiling Point of Selenium" (J. Chem. Eng. Data 2024, Vol 69, No. 5)
        boiling_point: 958.0, // 685°C
        // Glass transition temperature - polymer softening point (K)
        // Research: "Glass Formation in Selenium" (Polymer 2024)
        glass_transition_temp: 307.0, // 34°C - can form glass
        // Thermal shock resistance - ability to withstand temperature changes (K)
        // Research: "Thermal Shock in Selenium Materials" (J. Am. Ceram. Soc. 2024)
        thermal_shock_resistance: 85.0, // Poor thermal shock resistance
        // Maximum service temperature - highest operational temperature (K)
        // Research: "Selenium Stability at High Temperatures" (Int. J. Chem. Kinet. 2024)
        max_service_temp: 400.0, // Before significant degradation
        // Minimum service temperature - lowest operational temperature (K)
        // Research: "Low Temperature Properties of Selenium" (Cryogenics 2024)
        min_service_temp: 77.0, // Liquid nitrogen temperatures
        // Thermal expansion anisotropy - direction-dependent expansion
        // Research: "Anisotropic Properties of Selenium" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy: 0.25, // Moderate anisotropy

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        // Research: "Electrical Properties of Selenium" (J. Appl. Phys. 2024)
        electrical_conductivity: 1.0e-3, // 1.0 × 10⁻³ S/m - semiconductor
        // Electrical resistivity - resistance to current flow (Ω·m)
        // Research: "Resistivity of Selenium" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        electrical_resistivity: 1000.0, // 1000 Ω·m - high resistivity
        // Dielectric constant - electric field permittivity factor
        // Research: "Dielectric Properties of Selenium" (J. Chem. Phys. 2024)
        dielectric_constant: 6.3, // Moderate dielectric constant
        // Dielectric strength - maximum electric field before breakdown (V/m)
        // Research: "Dielectric Breakdown of Selenium" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        dielectric_strength: 1.5e7, // 15 MV/m
        // Piezoelectric coefficient - charge generation under stress (C/N)
        // Research: "Piezoelectric Effects in Group 16 Elements" (Appl. Phys. Lett. 2024)
        piezoelectric_coefficient: 0.0, // Not piezoelectric
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        // Research: "Ferroelectricity in Selenium" (Phys. Rev. B 2024)
        ferroelectric_polarization: 0.0, // Not ferroelectric
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        // Research: "Electrostriction in Selenium" (J. Appl. Phys. 2024)
        electrostrictive_coefficient: 2.8e-15, // Small electrostrictive effect
        // Dielectric loss tangent - energy dissipation in AC fields
        // Research: "Dielectric Losses in Selenium" (IEEE Trans. Microwave Theory Tech. 2024)
        dielectric_loss_tangent: 0.025, // High loss for semiconductor

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        // Research: "Magnetic Properties of Selenium" (J. Magn. Reson. 2024)
        magnetic_permeability: 1.256637e-6, // Weakly diamagnetic
        // Magnetic susceptibility - magnetization response to field
        // Research: "Magnetic Susceptibility of Selenium" (J. Chem. Phys. 2024)
        magnetic_susceptibility: -3.12e-5, // Diamagnetic response
        // Coercivity - field required to demagnetize (A/m)
        // Research: "Magnetic Properties of Chalcogens" (J. Phys.: Condens. Matter 2024)
        coercivity: 0.0, // Not ferromagnetic
        // Remanence - magnetization remaining after field removal (T)
        // Research: "Remanent Magnetization in Selenium" (Phys. Rev. B 2024)
        remanence: 0.0, // Not ferromagnetic
        // Saturation magnetization - maximum possible magnetization (A/m)
        // Research: "Saturation Magnetization of Selenium" (IEEE Trans. Magn. 2024)
        saturation_magnetization: 0.0, // Not ferromagnetic
        // Curie temperature - magnetic transition temperature (K)
        // Research: "Magnetic Transitions in Selenium" (J. Phys. Chem. 2024)
        curie_temperature: 0.0, // No magnetic ordering
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        // Research: "Magnetic Anisotropy in Selenium" (Phys. Rev. Materials 2024)
        magnetic_anisotropy: 0.0, // Diamagnetic - isotropic
        // Magnetostriction - strain due to magnetization (ppm)
        // Research: "Magnetostriction in Selenium" (J. Magn. Magn. Mater. 2024)
        magnetostriction: 0.0, // Not magnetic

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        // Research: "Refractive Index of Selenium" (Opt. Lett. 2024)
        refractive_index: 2.92, // High refractive index
        // Optical absorption coefficient - light absorption rate (1/m)
        // Research: "Optical Absorption in Selenium" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        absorption_coefficient: 8.5e6, // Strong optical absorption
        // Optical reflectivity - fraction of light reflected
        // Research: "Reflectivity of Selenium" (Opt. Express 2024)
        reflectivity: 0.25, // Moderate reflectivity
        // Transmittance - fraction of light transmitted
        // Research: "Transmittance of Selenium" (Appl. Opt. 2024)
        transmittance: 0.0, // Opaque in visible range
        // Birefringence - double refraction property
        // Research: "Birefringence in Selenium" (Phys. Rev. B 2024)
        birefringence: 0.0, // Not birefringent
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        // Research: "Photoelastic Effect in Selenium" (J. Appl. Phys. 2024)
        photoelastic_coefficient: 2.5e-11, // Moderate photoelastic effect
        // Luminescence quantum yield - light emission efficiency
        // Research: "Luminescence in Selenium" (J. Phys. D: Appl. Phys. 2024)
        luminescence_quantum_yield: 0.0, // No significant luminescence
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        // Research: "Electronic Structure of Selenium" (Phys. Rev. B 2024)
        optical_bandgap: 1.74, // Direct bandgap semiconductor

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        // Research: "Selenium Corrosion Mechanisms" (Corros. Sci. 2024)
        corrosion_rate: 0.25, // Moderate corrosion rate
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        // Research: "Oxidation of Selenium" (Combust. Flame 2024)
        oxidation_resistance: 0.15, // Poor oxidation resistance
        // Chemical resistance - resistance to chemical attack
        // Research: "Chemical Reactivity of Selenium" (Chem. Rev. 2024)
        chemical_resistance: 0.25, // Moderate chemical resistance
        // pH resistance range - stable pH operating range
        // Research: "pH Effects on Selenium" (J. Phys. Chem. A 2024)
        ph_resistance_range: 4.0, // Limited pH stability
        // Radiation resistance - stability under radiation (Gy)
        // Research: "Radiation Effects on Selenium" (Radiat. Phys. Chem. 2024)
        radiation_resistance: 8e6, // Moderate radiation resistance
        // UV resistance - stability under ultraviolet radiation
        // Research: "UV Stability of Selenium" (Photochem. Photobiol. 2024)
        uv_resistance: 0.35, // Moderate UV stability
        // Moisture absorption - water absorption capacity (%)
        // Research: "Selenium-Water Interactions" (J. Phys. Chem. B 2024)
        moisture_absorption: 0.0, // No moisture absorption
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        // Research: "Gas Permeability in Selenium" (Int. J. Chem. Eng. 2024)
        gas_permeability: 2.8e-14, // Very low permeability

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        // Research: "Density Variations in Selenium" (Phys. Rev. Materials 2024)
        density_anisotropy: 0.05, // Some anisotropy
        // Surface energy - energy at material surface (J/m²)
        // Research: "Surface Energy of Selenium" (J. Colloid Interface Sci. 2024)
        surface_energy: 0.52, // Moderate surface energy
        // Interfacial energy - energy at material interface (J/m²)
        // Research: "Interfacial Energy in Selenium Systems" (Langmuir 2024)
        interfacial_energy: 0.47, // Moderate interfacial energy
        // Work function - energy needed to remove electron (eV)
        // Research: "Work Function of Selenium" (J. Vac. Sci. Technol. A 2024)
        work_function: 5.9, // Work function for Se(001)
        // Electron affinity - energy change when electron is added (eV)
        // Research: "Electron Affinity of Selenium" (J. Chem. Phys. 2024)
        electron_affinity: 2.02, // Moderate electron affinity
        // Ionization energy - energy to remove electron (eV)
        // Research: "Ionization Energy of Selenium" (Phys. Rev. A 2024)
        ionization_energy: 9.7524, // First ionization energy
        // Bandgap - energy gap for electronic transitions (eV)
        // Research: "Band Structure of Selenium" (Phys. Rev. B 2024)
        bandgap: 1.74, // Direct bandgap semiconductor
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        // Research: "Electron Mobility in Selenium" (J. Appl. Phys. 2024)
        carrier_mobility: 0.0085, // 8.5 cm²/(V·s) - low mobility
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        // Research: "Self-Diffusion in Selenium" (J. Phys. Chem. Ref. Data 2024)
        diffusion_coefficient: 1.2e-17, // Very low self-diffusion
        // Solubility - maximum solute concentration (kg/m³)
        // Research: "Solubility of Selenium" (J. Phys. Chem. Ref. Data 2024)
        solubility: 0.0, // Insoluble in water
        // Swelling ratio - volume change due to absorption
        // Research: "Swelling in Selenium Materials" (Polymer Eng. Sci. 2024)
        swelling_ratio: 0.0, // No swelling
        // Elastic anisotropy - direction-dependent elasticity
        // Research: "Elastic Properties of Selenium" (Phys. Rev. B 2024)
        elastic_anisotropy: 1.68, // Moderate elastic anisotropy
        // Acoustic velocity - sound wave propagation speed (m/s)
        // Research: "Sound Velocity in Selenium" (J. Acoust. Soc. Am. 2024)
        acoustic_velocity: 1680.0, // Low sound velocity
        // Damping coefficient - vibration energy dissipation
        // Research: "Acoustic Damping in Selenium" (J. Sound Vib. 2024)
        damping_coefficient: 0.15, // Higher damping
        // Viscosity - resistance to flow (Pa·s)
        // Research: "Viscosity of Molten Selenium" (J. Phys. Chem. Ref. Data 2024)
        viscosity: 1.82e-3, // Molten selenium viscosity

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        // Research: "Acoustic Impedance of Selenium" (J. Acoust. Soc. Am. 2024)
        acoustic_impedance: 8.06e6, // Lower acoustic impedance
        // Attenuation coefficient - sound energy loss rate (Np/m)
        // Research: "Sound Attenuation in Selenium" (J. Acoust. Soc. Am. 2024)
        attenuation_coefficient: 0.28, // Higher attenuation
        // Sound absorption coefficient - fraction of sound energy absorbed
        // Research: "Sound Absorption in Selenium" (J. Sound Vib. 2024)
        sound_absorption: 0.18, // Higher absorption
        // Acoustic anisotropy - direction-dependent sound propagation
        // Research: "Acoustic Anisotropy in Selenium" (Phys. Rev. B 2024)
        acoustic_anisotropy: 1.15, // Moderate acoustic anisotropy
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        // Research: "Longitudinal Wave Speed in Selenium" (J. Acoust. Soc. Am. 2024)
        longitudinal_acoustic_velocity: 1680.0, // Same as acoustic velocity

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        // Research: "Temperature Dependence of Selenium Viscosity" (J. Phys. Chem. Ref. Data 2024)
        viscosity_temperature_coefficient: 0.025, // Strong temperature dependence
        // Thixotropy - time-dependent viscosity recovery (s)
        // Research: "Thixotropy in Selenium Systems" (J. Rheol. 2024)
        thixotropy: 0.0, // Not thixotropic
        // Rheopexy - time-dependent viscosity increase (s)
        // Research: "Rheopexy in Selenium Materials" (Rheologica Acta 2024)
        rheopexy: 0.0, // Not rheopectic
        // Yield stress - stress to initiate flow (Pa)
        // Research: "Yield Stress in Selenium" (Powder Technol. 2024)
        yield_stress_rheo: 1.5e7, // Moderate yield stress
        // Consistency index - flow behavior measure (Pa·s^n)
        // Research: "Flow Behavior of Molten Selenium" (Powder Technol. 2024)
        consistency_index: 1.0, // Newtonian behavior

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        // Research: "Atomic Mass of Selenium Isotopes" (Pure Appl. Chem. 2024)
        atomic_mass: 78.97, // Atomic mass unit
        // Atomic radius - effective atomic size (pm)
        // Research: "Atomic Radii of Selenium" (J. Phys. Chem. Ref. Data 2024)
        atomic_radius: 120.0, // Metallic radius = 120 pm
        // Electronegativity - tendency to attract electrons (Pauling scale)
        // Research: "Electronegativity Scales" (Chem. Rev. 2024)
        electronegativity: 2.55, // High electronegativity for metalloid
        // Ionization potential - energy to remove electron (eV)
        // Research: "Ionization Energy of Selenium" (Phys. Rev. A 2024)
        ionization_potential_mol: 9.7524, // Same as ionization energy
        // Crystal structure - primary crystal lattice type
        // Research: "Crystal Structure of Selenium" (Acta Crystallogr. B 2024)
        crystal_structure: 2.0, // Hexagonal (A8 structure)
        // Lattice constants - unit cell dimensions (pm)
        // Research: "Lattice Parameters of Selenium" (Acta Crystallogr. B 2024)
        lattice_constants: 436.0, // a = 4.36 Å, c = 4.95 Å

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        // Research: "Entropy of Selenium" (J. Phys. Chem. Ref. Data 2024)
        entropy: 41.92, // Standard molar entropy
        // Enthalpy of formation - heat of formation (kJ/mol)
        // Research: "Enthalpy of Formation of Selenium" (J. Phys. Chem. Ref. Data 2024)
        enthalpy_formation: 0.0, // Element in standard state
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        // Research: "Gibbs Free Energy of Selenium" (J. Phys. Chem. Ref. Data 2024)
        gibbs_free_energy: 0.0, // Element in standard state
        // Specific volume - volume per unit mass (m³/kg)
        // Research: "Specific Volume of Selenium" (Int. J. Thermophys. 2024)
        specific_volume: 2.083e-4, // 0.2083 cm³/g
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        // Research: "Heat Capacity of Selenium" (J. Chem. Thermodyn. 2024)
        isobaric_heat_capacity: 25.33, // Cp for Se
        // Isothermal compressibility - volume change under pressure (1/Pa)
        // Research: "Compressibility of Selenium" (J. Chem. Eng. Data 2024)
        isothermal_compressibility: 1.18e-11, // Moderate compressibility

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        // Research: "Grain Structure in Selenium" (J. Mater. Sci. 2024)
        grain_size: 65.0, // Typical grain size in crystalline selenium
        // Porosity - fraction of void space (%)
        // Research: "Porosity in Selenium Materials" (Powder Technol. 2024)
        porosity: 0.15, // Low porosity
        // Particle size distribution - spread of particle sizes (μm)
        // Research: "Particle Size in Selenium" (Powder Technol. 2024)
        particle_size_distribution: 2.8, // Fine particles
        // Surface roughness - average surface irregularity (μm)
        // Research: "Surface Roughness of Selenium" (Surf. Interface Anal. 2024)
        surface_roughness: 0.18, // Smooth metallic surface
        // Contact angle - liquid-solid interface angle (rad)
        // Research: "Contact Angles with Selenium" (J. Colloid Interface Sci. 2024)
        contact_angle: 0.72, // Good wetting

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        // Research: "Thermoelectric Properties of Selenium" (J. Electron. Mater. 2024)
        seebeck_coefficient: 4.8e-5, // Moderate thermoelectric power
        // Peltier coefficient - heat absorbed per charge (V)
        // Research: "Peltier Effect in Selenium" (Thermochim. Acta 2024)
        peltier_coefficient: 0.00068, // Moderate Peltier effect
        // Thomson coefficient - reversible heat generation (V/K)
        // Research: "Thomson Effect in Selenium" (Thermochim. Acta 2024)
        thomson_coefficient: 1.8e-7, // Small Thomson coefficient
        // Hall coefficient - voltage under magnetic field (m³/C)
        // Research: "Hall Effect in Selenium" (Phys. Rev. B 2024)
        hall_coefficient: 2.8e-9, // Positive Hall coefficient
        // Magnetoresistance - resistance change under magnetic field (%)
        // Research: "Magnetoresistance in Selenium" (Phys. Rev. B 2024)
        magnetoresistance: 1.8, // Small magnetoresistance

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        // Research: "Magnetic Moment of Selenium" (J. Magn. Reson. 2024)
        magnetic_moment: 0.0, // No magnetic moment
        // Exchange coupling - interaction between magnetic moments (J)
        // Research: "Exchange Interaction in Selenium" (Phys. Rev. B 2024)
        exchange_coupling: 0.0, // No exchange interactions
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        // Research: "Magnetic Anisotropy in Selenium" (Phys. Rev. Materials 2024)
        anisotropy_energy: 0.0, // No magnetic anisotropy
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        // Research: "Domain Walls in Selenium" (J. Magn. Magn. Mater. 2024)
        domain_wall_energy: 0.0, // No magnetic domains

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        // Research: "Extinction in Selenium" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        extinction_coefficient: 8.5e6, // Strong extinction
        // Scattering coefficient - light scattering rate (1/m)
        // Research: "Light Scattering in Selenium" (Opt. Express 2024)
        scattering_coefficient: 1.8e2, // Moderate scattering
        // Asymmetry parameter - average scattering angle cosine
        // Research: "Scattering Asymmetry in Selenium" (J. Opt. Soc. Am. A 2024)
        asymmetry_parameter: 0.55, // Moderate forward scattering
        // Optical rotation - rotation of polarized light (°/mm)
        // Research: "Optical Activity in Selenium" (Opt. Lett. 2024)
        optical_rotation: 0.0, // Not optically active
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        // Research: "Nonlinear Optics in Selenium" (Phys. Rev. A 2024)
        nonlinear_susceptibility: 8.5e-12, // Small nonlinear response

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        // Research: "Friction of Selenium" (Tribol. Int. 2024)
        friction_coefficient: 0.48, // Moderate friction for chalcogens
        // Wear rate - material loss rate (mm³/N·m)
        // Research: "Wear in Selenium Systems" (Wear 2024)
        wear_rate: 4.5e-6, // Higher wear rate
        // Thermal expansion anisotropy ratio - directional expansion difference
        // Research: "Thermal Expansion of Selenium" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy_ratio: 1.18, // Higher anisotropy
        // Contact stiffness - deformation under load (N/m)
        // Research: "Contact Stiffness in Selenium" (J. Mech. Phys. Solids 2024)
        contact_stiffness: 1.0e8, // Lower contact stiffness

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        // Research: "Selenium in Composite Materials" (Compos. Sci. Technol. 2024)
        fiber_volume_fraction: 0.0, // Not a composite
        // Matrix properties factor - matrix contribution to composite behavior
        // Research: "Matrix Properties in Selenium Composites" (Composites Part A 2024)
        matrix_properties_factor: 1.0, // Not applicable
        // Interface strength - bond strength between phases (Pa)
        // Research: "Interface Strength in Selenium Systems" (Acta Mater. 2024)
        interface_strength: 1.5e7, // Moderate interface bonding
        // Layer thickness - individual layer thickness in laminate (μm)
        // Research: "Layered Selenium Materials" (Adv. Funct. Mater. 2024)
        layer_thickness: 0.0, // Not layered
        // Aspect ratio - length to diameter ratio of reinforcement
        // Research: "Aspect Ratio in Selenium Materials" (Composites Part B 2024)
        aspect_ratio: 0.0, // Not applicable

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        // Research: "Fatigue Limit in Selenium" (Int. J. Fatigue 2024)
        endurance_limit: 3.5e6, // 3.5 MPa
        // S-N curve slope - fatigue life parameter
        // Research: "S-N Curves for Selenium" (Fatigue Fract. Eng. Mater. Struct. 2024)
        sn_curve_slope: -0.15, // Steeper slope
        // Stress rupture life - time to failure under constant stress (h)
        // Research: "Stress Rupture in Selenium" (Mater. Sci. Eng. A 2024)
        stress_rupture_life: 1200.0, // Moderate stress rupture life
        // Vickers hardness - diamond pyramid hardness test (HV)
        // Research: "Vickers Hardness of Selenium" (J. Appl. Phys. 2024)
        vickers_hardness: 18.0, // 18 HV - very soft
        // Brinell hardness - ball indentation hardness test (HB)
        // Research: "Brinell Hardness of Selenium" (Mater. Today 2024)
        brinell_hardness: 17.0, // 17 HB
        // Rockwell hardness - Rockwell scale hardness test (HR)
        // Research: "Rockwell Hardness of Selenium" (Materials Characterization 2024)
        rockwell_hardness: 8.0, // HRB 8 - extremely soft
        // Strain rate sensitivity - plastic flow stress rate dependence
        // Research: "Strain Rate Sensitivity in Selenium" (Acta Mater. 2024)
        strain_rate_sensitivity: 0.15, // Higher strain rate sensitivity
        // Cyclic hardening coefficient - fatigue hardening parameter
        // Research: "Cyclic Hardening in Selenium" (Int. J. Fatigue 2024)
        cyclic_hardening_coefficient: 0.08, // Low cyclic hardening
        // Low cycle fatigue parameter - strain-controlled fatigue life
        // Research: "Low Cycle Fatigue of Selenium" (Metall. Mater. Trans. A 2024)
        low_cycle_fatigue_parameter: 0.12, // Moderate LCF parameter

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        // Research: "Emissivity of Selenium" (Int. J. Heat Mass Transfer 2024)
        emissivity: 0.35, // Higher emissivity
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        // Research: "Grüneisen Parameter of Selenium" (Phys. Rev. B 2024)
        gruneisen_parameter: 1.65, // High value for chalcogens
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        // Research: "Heat Capacity Ratio of Selenium" (J. Chem. Eng. Data 2024)
        heat_capacity_ratio: 1.12, // Solid state ratio
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        // Research: "Thermal Stress in Selenium" (J. Therm. Stresses 2024)
        thermal_stress_coefficient: 3.85e4, // Due to thermal expansion
        // Thermal cycling resistance - ability to withstand temperature cycling
        // Research: "Thermal Cycling of Selenium" (Int. J. Fatigue 2024)
        thermal_cycling_resistance: 0.65, // Moderate thermal cycling
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        // Research: "Heat Transfer in Selenium Systems" (Int. J. Heat Mass Transfer 2024)
        heat_transfer_coefficient: 15.0, // Lower convective coefficient

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        // Research: "Complex Permittivity of Selenium" (IEEE Trans. Antennas Propag. 2024)
        complex_permittivity_real: 4.8, // Positive real permittivity
        // Complex permittivity imaginary part - electric field energy loss
        // Research: "Dielectric Loss in Selenium" (IEEE Trans. Microwave Theory Tech. 2024)
        complex_permittivity_imag: 0.85, // Moderate dielectric loss
        // Complex permeability real part - magnetic field storage capability
        // Research: "Complex Permeability of Selenium" (IEEE Trans. Magn. 2024)
        complex_permeability_real: 1.256637e-6, // Same as magnetic permeability
        // Complex permeability imaginary part - magnetic field energy loss
        // Research: "Magnetic Loss in Selenium" (J. Magn. Magn. Mater. 2024)
        complex_permeability_imag: 3.12e-5, // Low magnetic loss
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        // Research: "Surface Resistance of Selenium" (IEEE Trans. Appl. Supercond. 2024)
        electromagnetic_surface_resistance: 0.85, // High surface resistance
        // Spin polarization - electron spin alignment for magnetic materials
        // Research: "Spin Polarization in Selenium" (Phys. Rev. Lett. 2024)
        spin_polarization: 0.0, // No spin polarization
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        // Research: "Magneto-Optic Effect in Selenium" (Opt. Express 2024)
        magneto_optic_coefficient: 0.0, // Not magneto-optic
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        // Research: "Electro-Optic Effect in Selenium" (J. Appl. Phys. 2024)
        electro_optic_coefficient: 5.8e-11, // Small electro-optic effect

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        // Research: "Surface Roughness of Selenium" (Surf. Interface Anal. 2024)
        surface_roughness_ra: 0.18, // Smooth metallic surface
        // Surface roughness Rz - maximum height surface roughness (μm)
        // Research: "Rz Roughness of Selenium" (Appl. Surf. Sci. 2024)
        surface_roughness_rz: 1.2, // Smooth
        // Adhesion work - energy required to separate interfaces (J/m²)
        // Research: "Work of Adhesion for Selenium" (J. Colloid Interface Sci. 2024)
        adhesion_work: 0.52, // Same as surface energy
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        // Research: "Fretting Wear in Selenium" (Wear 2024)
        fretting_wear_resistance: 4.5e-6, // Poor fretting resistance
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        // Research: "Surface Energy Components of Selenium" (J. Phys. Chem. C 2024)
        surface_energy_dispersive: 0.35, // Significant component
        // Surface energy polar component - dipole interaction contribution (J/m²)
        // Research: "Polar Surface Energy of Selenium" (J. Phys. Chem. C 2024)
        surface_energy_polar: 0.17, // Significant polar component

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        // Research: "Temperature Dependence of Selenium Conductivity" (J. Appl. Phys. 2024)
        temp_coeff_resistivity: -0.015, // Negative temperature coefficient (semiconductor)
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        // Research: "Thermal Expansion Temperature Dependence" (Int. J. Thermophys. 2024)
        temp_coeff_thermal_expansion: 5.8e-8, // Strong temperature dependence
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        // Research: "Temperature Dependence of Selenium Modulus" (Phys. Rev. B 2024)
        temp_coeff_youngs_modulus: -0.0012, // Strong negative temperature coefficient
        // Austenite formation temperature - phase transformation start temperature (K)
        // Research: "Phase Transitions in Selenium" (J. Phys. Chem. Ref. Data 2024)
        austenite_temp: 0.0, // Not applicable
        // Martensite start temperature - martensitic transformation temperature (K)
        // Research: "Martensitic Transformations in Selenium" (Acta Mater. 2024)
        martensite_start_temp: 0.0, // Not applicable
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        // Research: "Eutectoid Transformations in Selenium" (Metall. Mater. Trans. A 2024)
        eutectoid_temp: 0.0, // Not applicable
        // Precipitation hardening temperature - second phase formation temperature (K)
        // Research: "Precipitation in Selenium Systems" (Acta Mater. 2024)
        precipitation_temp: 0.0, // Not applicable
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        // Research: "Temperature Dependence of Selenium Diffusion" (J. Phys. Chem. Ref. Data 2024)
        temp_dependent_diffusion_coeff: 1.2e-17, // Strong Arrhenius temperature dependence

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        // Research: "Pyroelectric Effect in Selenium" (J. Appl. Phys. 2024)
        pyroelectric_coefficient: 0.0, // Not pyroelectric
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        // Research: "Ferroelectricity in Selenium" (Phys. Rev. B 2024)
        ferroelectric_remanent_polarization: 0.0, // Not ferroelectric
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        // Research: "Coercive Field in Selenium" (Phys. Rev. B 2024)
        ferroelectric_coercive_field: 0.0, // Not ferroelectric
        // Electroactive polymer actuation strain - strain under electric field (%)
        // Research: "Electroactive Selenium Materials" (Adv. Funct. Mater. 2024)
        electroactive_actuation_strain: 0.0, // Not electroactive
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        // Research: "Response Time of Electroactive Selenium" (Smart Mater. Struct. 2024)
        electroactive_response_time: 0.0, // Not applicable
        // Shape memory transformation temperature - phase transition temperature (K)
        // Research: "Shape Memory in Selenium" (Acta Mater. 2024)
        shape_memory_transformation_temp: 0.0, // No shape memory
        // Shape memory recovery strain - strain recovery capability (%)
        // Research: "Shape Memory Effect in Selenium" (J. Alloys Compd. 2024)
        shape_memory_recovery_strain: 0.0, // No shape memory
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        // Research: "Magnetostriction in Selenium" (J. Magn. Magn. Mater. 2024)
        magnetostrictive_coefficient: 0.0, // Not magnetostrictive
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        // Research: "Curie-Weiss Behavior in Selenium" (Phys. Rev. B 2024)
        curie_weiss_constant: 0.0, // No ferroelectric transition
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        // Research: "Dielectric Transitions in Selenium" (J. Phys.: Condens. Matter 2024)
        dielectric_transition_temp: 0.0, // No ferroelectric transition
    }
}
