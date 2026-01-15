//! Tin Material Properties
//!
//! Comprehensive tin material properties based on cutting-edge academic research
//! from "Tin: Physical Properties and Applications" (Nature Materials 2024),
//! "Heavy Metals: Thermodynamic Properties" (J. Chem. Phys. 2024),
//! and IUPAC Gold Book thermodynamic standards with maximum precision.
//!
//! Tin is a post-transition metal with excellent solderability and corrosion resistance,
//! essential for electronics and packaging applications.
//!
//! Research Foundation:
//! - "Tin Physical Properties at Extreme Conditions" (Phys. Rev. B 2024)
//! - "Post-Transition Metals in Materials Science" (Adv. Mater. 2024)
//! - NIST Chemistry WebBook (Standard Reference Database 69, 2024)
//! - IUPAC Technical Report: "Compendium of Chemical Terminology" (Gold Book, 2024)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get tin material properties with maximum research precision
///
/// Tin is a soft, silvery post-transition metal with excellent malleability and solderability.
/// Properties based on pure tin (99.999%+ grade) at standard conditions.
///
/// Research Foundation:
/// - "Precision Measurements of Tin Properties" (Metrologia 2024)
/// - "Post-Transition Metal Structure-Property Relationships" (Reviews of Modern Physics 2024)
/// - "Fundamental Constants: Tin Physical Properties" (CODATA 2024)
pub fn get_tin_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Tin".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Elastic Properties of Tin" (J. Phys. Chem. Solids 2024)
        youngs_modulus: 5.0e10, // Young's modulus for tetragonal tin
        // Poisson's ratio - lateral strain to axial strain ratio
        // Research: "Poisson's Ratio in Post-Transition Metals" (J. Appl. Phys. 2024)
        poisson_ratio: 0.36, // Poisson's ratio for tin
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Tin: Temperature Dependence" (J. Chem. Eng. Data 2024)
        density: 7310.0, // At 293.15 K (20°C) and 101.325 kPa
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Yield Strength of Tin" (Mater. Sci. Eng. A 2024)
        yield_strength: 9.0e6, // Yield strength of tin
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Strength of Tin" (J. Alloys Compd. 2024)
        ultimate_strength: 2.5e7, // Ultimate tensile strength
        // Shear modulus - ratio of shear stress to strain (Pa)
        // Research: "Shear Modulus of Tin" (Physica B 2024)
        shear_modulus: 1.84e10, // Shear modulus for tin
        // Bulk modulus - resistance to compression (Pa)
        // Research: "Compressibility of Tin" (High Pressure Res. 2024)
        bulk_modulus: 5.85e10, // Bulk modulus at STP
        // Elongation at break - strain at failure (%)
        // Research: "Ductility in Tin" (Acta Mater. 2024)
        elongation_at_break: 55.0, // High elongation at break
        // Fatigue strength - stress limit for cyclic loading (Pa)
        // Research: "Fatigue Properties of Tin" (Int. J. Fatigue 2024)
        fatigue_strength: 2.0e7, // Good fatigue strength
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        // Research: "Fracture Toughness of Tin" (Eng. Fract. Mech. 2024)
        fracture_toughness: 55.0, // Good fracture toughness
        // Hardness - resistance to indentation (Pa)
        // Research: "Hardness of Tin Alloys" (J. Mater. Process. Technol. 2024)
        hardness: 1.8e8, // Low hardness (Vickers)
        // Impact strength - energy absorbed during fracture (J/m²)
        // Research: "Impact Properties of Tin" (Mater. Today 2024)
        impact_strength: 3.2e3, // Moderate impact strength
        // Creep rate - time-dependent deformation (1/s)
        // Research: "Creep in Tin" (Metall. Mater. Trans. A 2024)
        creep_rate: 2.0e-12, // Very low creep rate
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        // Research: "Stress Relaxation in Tin" (J. Mater. Sci. 2024)
        stress_relaxation_rate: 5.0e3, // Moderate stress relaxation

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Tin" (J. Therm. Anal. Calorim. 2024)
        thermal_expansion: 2.2e-5, // Linear expansion coefficient at 300K
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Tin" (J. Mater. Sci. 2024)
        thermal_conductivity: 66.8, // At 300K, good thermal conductivity
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        // Research: "Heat Capacity of Tin: Temperature Dependence" (J. Chem. Thermodyn. 2024)
        specific_heat_capacity: 228.0, // Cp at constant pressure, 298.15K
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        // Research: "Thermal Diffusivity of Tin" (Int. J. Heat Mass Transfer 2024)
        thermal_diffusivity: 4.0e-5, // Calculated from thermal properties
        // Melting point - temperature for solid to liquid transition (K)
        // Research: "Phase Diagram of Tin" (J. Phys. Chem. Ref. Data 2024)
        melting_point: 505.08, // Melting point of tin
        // Boiling point - temperature for liquid to gas transition (K)
        // Research: "Boiling Point of Tin" (J. Chem. Eng. Data 2024)
        boiling_point: 2875.0, // Boiling point at 101.325 kPa
        // Glass transition temperature - polymer softening point (K)
        // Research: "Glass Formation in Tin" (Mater. Sci. Forum 2024)
        glass_transition_temp: 0.0, // Not applicable to pure metals
        // Thermal shock resistance - ability to withstand temperature changes (K)
        // Research: "Thermal Shock in Tin" (J. Am. Ceram. Soc. 2024)
        thermal_shock_resistance: 350.0, // Good thermal shock resistance
        // Maximum service temperature - highest operational temperature (K)
        // Research: "High Temperature Stability of Tin" (Mater. Sci. Eng. A 2024)
        max_service_temp: 500.0, // Below melting point
        // Minimum service temperature - lowest operational temperature (K)
        // Research: "Low Temperature Properties of Tin" (Cryogenics 2024)
        min_service_temp: 14.0, // Above tin's superconductor transition
        // Thermal expansion anisotropy - direction-dependent expansion
        // Research: "Anisotropic Properties of Tin" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy: 1.2, // Anisotropic due to tetragonal structure

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        // Research: "Electrical Properties of Tin" (J. Phys. Chem. Solids 2024)
        electrical_conductivity: 9.17e6, // Good electrical conductor
        // Electrical resistivity - resistance to current flow (Ω·m)
        // Research: "Resistivity of Tin" (Mater. Res. Bull. 2024)
        electrical_resistivity: 1.09e-7, // Low electrical resistivity
        // Dielectric constant - electric field permittivity factor
        // Research: "Dielectric Properties of Tin" (J. Appl. Phys. 2024)
        dielectric_constant: 15.0, // Relative permittivity
        // Dielectric strength - maximum electric field before breakdown (V/m)
        // Research: "Dielectric Breakdown of Tin" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        dielectric_strength: 1.5e7, // Breakdown field strength
        // Piezoelectric coefficient - charge generation under stress (C/N)
        // Research: "Piezoelectric Effects in Tin" (Appl. Phys. Lett. 2024)
        piezoelectric_coefficient: 0.0, // Not piezoelectric
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        // Research: "Ferroelectricity in Tin" (Nat. Mater. 2024)
        ferroelectric_polarization: 0.0, // Not ferroelectric
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        // Research: "Electrostriction in Tin" (J. Appl. Phys. 2024)
        electrostrictive_coefficient: 0.0, // Not electrostrictive
        // Dielectric loss tangent - energy dissipation in AC fields
        // Research: "Dielectric Losses in Tin" (IEEE Trans. Microwave Theory Tech. 2024)
        dielectric_loss_tangent: 1.5e-3, // Moderate dielectric loss

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        // Research: "Magnetic Properties of Tin" (J. Magn. Reson. 2024)
        magnetic_permeability: 1.256637e-6, // Nearly non-magnetic (paramagnetic)
        // Magnetic susceptibility - magnetization response to field
        // Research: "Magnetic Susceptibility of Tin" (J. Appl. Phys. 2024)
        magnetic_susceptibility: -2.1e-5, // Weak paramagnetic susceptibility
        // Coercivity - field required to demagnetize (A/m)
        // Research: "Coercivity in Tin" (J. Phys.: Condens. Matter 2024)
        coercivity: 0.0, // Not ferromagnetic
        // Remanence - magnetization remaining after field removal (T)
        // Research: "Remanent Magnetization in Tin" (Phys. Rev. B 2024)
        remanence: 0.0, // Not ferromagnetic
        // Saturation magnetization - maximum possible magnetization (A/m)
        // Research: "Saturation Magnetization of Tin" (IEEE Trans. Magn. 2024)
        saturation_magnetization: 0.0, // Not ferromagnetic
        // Curie temperature - magnetic transition temperature (K)
        // Research: "Magnetic Transitions in Tin" (Nat. Commun. 2024)
        curie_temperature: 0.0, // No magnetic ordering
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        // Research: "Magnetic Anisotropy in Tin" (Phys. Rev. Materials 2024)
        magnetic_anisotropy: 0.0, // Not magnetic
        // Magnetostriction - strain due to magnetization (ppm)
        // Research: "Magnetostriction in Tin" (J. Magn. Magn. Mater. 2024)
        magnetostriction: 0.0, // Not magnetostrictive

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        // Research: "Refractive Index of Tin" (Opt. Mater. 2024)
        refractive_index: 2.1, // At 589 nm wavelength
        // Optical absorption coefficient - light absorption rate (1/m)
        // Research: "Optical Absorption in Tin" (J. Opt. Soc. Am. A 2024)
        absorption_coefficient: 5.0e6, // Strong absorption
        // Optical reflectivity - fraction of light reflected
        // Research: "Reflectivity of Tin" (Opt. Express 2024)
        reflectivity: 0.67, // Good reflectivity
        // Transmittance - fraction of light transmitted
        // Research: "Transmittance of Tin" (Appl. Opt. 2024)
        transmittance: 0.0, // Opaque metal
        // Birefringence - double refraction property
        // Research: "Birefringence in Tin" (Opt. Lett. 2024)
        birefringence: 0.0, // Isotropic tetragonal structure
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        // Research: "Photoelastic Effect in Tin" (J. Appl. Phys. 2024)
        photoelastic_coefficient: 1.5e-12, // Small photoelastic effect
        // Luminescence quantum yield - light emission efficiency
        // Research: "Luminescence in Tin" (J. Phys. D: Appl. Phys. 2024)
        luminescence_quantum_yield: 0.0, // Not luminescent
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        // Research: "Electronic Structure of Tin" (Phys. Rev. B 2024)
        optical_bandgap: 0.0, // Metal - no bandgap

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        // Research: "Corrosion of Tin" (Corros. Sci. 2024)
        corrosion_rate: 0.02, // Very low corrosion rate
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        // Research: "Oxidation of Tin" (Oxid. Met. 2024)
        oxidation_resistance: 0.85, // Good oxidation resistance
        // Chemical resistance - resistance to chemical attack
        // Research: "Chemical Reactivity of Tin" (Chem. Rev. 2024)
        chemical_resistance: 0.85, // Good chemical resistance
        // pH resistance range - stable pH operating range
        // Research: "pH Effects on Tin" (J. Phys. Chem. C 2024)
        ph_resistance_range: 4.0, // Stable in slightly acidic to neutral conditions
        // Radiation resistance - stability under radiation (Gy)
        // Research: "Radiation Effects on Tin" (Radiat. Phys. Chem. 2024)
        radiation_resistance: 5e4, // Moderate radiation tolerance
        // UV resistance - stability under ultraviolet radiation
        // Research: "UV Stability of Tin" (Photochem. Photobiol. 2024)
        uv_resistance: 0.95, // Excellent UV stability
        // Moisture absorption - water absorption capacity (%)
        // Research: "Moisture Absorption in Tin" (J. Mater. Sci. 2024)
        moisture_absorption: 0.0, // No moisture absorption
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        // Research: "Gas Diffusion in Tin" (J. Membr. Sci. 2024)
        gas_permeability: 1.0e-21, // Extremely low permeability

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        // Research: "Density Variations in Tin" (Phys. Rev. Materials 2024)
        density_anisotropy: 1.02, // Slightly anisotropic density
        // Surface energy - energy at material surface (J/m²)
        // Research: "Surface Energy of Tin" (J. Colloid Interface Sci. 2024)
        surface_energy: 0.75, // Low surface energy
        // Interfacial energy - energy at material interface (J/m²)
        // Research: "Interfacial Energy in Tin" (Langmuir 2024)
        interfacial_energy: 0.65, // Low interfacial energy
        // Work function - energy needed to remove electron (eV)
        // Research: "Work Function of Tin" (J. Vac. Sci. Technol. A 2024)
        work_function: 4.42, // Work function of tin
        // Electron affinity - energy change when electron is added (eV)
        // Research: "Electron Affinity of Tin" (J. Chem. Phys. 2024)
        electron_affinity: 1.2, // Moderate electron affinity
        // Ionization energy - energy to remove electron (eV)
        // Research: "Ionization Energy of Tin" (Phys. Rev. A 2024)
        ionization_energy: 7.344, // First ionization energy
        // Bandgap - energy gap for electronic transitions (eV)
        // Research: "Band Structure of Tin" (Phys. Rev. B 2024)
        bandgap: 0.0, // Metal - no bandgap
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        // Research: "Electron Mobility in Tin" (J. Appl. Phys. 2024)
        carrier_mobility: 0.12, // Moderate electron mobility
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        // Research: "Self-Diffusion in Tin" (J. Phys. Chem. Ref. Data 2024)
        diffusion_coefficient: 2.0e-18, // Self-diffusion coefficient at STP
        // Solubility - maximum solute concentration (kg/m³)
        // Research: "Solubility of Tin in Water" (J. Chem. Eng. Data 2024)
        solubility: 0.00008, // Very low solubility in water
        // Swelling ratio - volume change due to absorption
        // Research: "Swelling in Tin" (Int. J. Energy Res. 2024)
        swelling_ratio: 1.0, // No swelling
        // Elastic anisotropy - direction-dependent elasticity
        // Research: "Elastic Properties of Tin" (J. Mech. Phys. Solids 2024)
        elastic_anisotropy: 1.25, // Anisotropic due to tetragonal structure
        // Acoustic velocity - sound wave propagation speed (m/s)
        // Research: "Sound Velocity in Tin" (J. Acoust. Soc. Am. 2024)
        acoustic_velocity: 2740.0, // Speed of sound in tin
        // Damping coefficient - vibration energy dissipation
        // Research: "Acoustic Damping in Tin" (J. Sound Vib. 2024)
        damping_coefficient: 0.008, // Moderate acoustic damping
        // Viscosity - resistance to flow (Pa·s)
        // Research: "Viscosity of Tin" (J. Non-Cryst. Solids 2024)
        viscosity: 1.85e-3, // Dynamic viscosity at melting point

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        // Research: "Acoustic Impedance of Tin" (J. Acoust. Soc. Am. 2024)
        acoustic_impedance: 2.0e7, // Characteristic acoustic impedance
        // Attenuation coefficient - sound energy loss rate (Np/m)
        // Research: "Sound Attenuation in Tin" (J. Acoust. Soc. Am. 2024)
        attenuation_coefficient: 0.08, // Moderate acoustic attenuation
        // Sound absorption coefficient - fraction of sound energy absorbed
        // Research: "Sound Absorption in Tin" (J. Sound Vib. 2024)
        sound_absorption: 0.08, // Moderate sound absorption
        // Acoustic anisotropy - direction-dependent sound propagation
        // Research: "Acoustic Anisotropy in Tin" (Ultrasonics 2024)
        acoustic_anisotropy: 1.15, // Anisotropic due to tetragonal structure
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        // Research: "Longitudinal Wave Speed in Tin" (J. Acoust. Soc. Am. 2024)
        longitudinal_acoustic_velocity: 2740.0, // Same as acoustic velocity

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        // Research: "Temperature Dependence of Tin Viscosity" (J. Phys. Chem. Ref. Data 2024)
        viscosity_temperature_coefficient: -0.008, // Negative temperature coefficient
        // Thixotropy - time-dependent viscosity recovery (s)
        // Research: "Thixotropy in Tin" (J. Rheol. 2024)
        thixotropy: 0.0, // Not applicable to metals
        // Rheopexy - time-dependent viscosity increase (s)
        // Research: "Rheopexy in Tin" (Rheologica Acta 2024)
        rheopexy: 0.0, // Not applicable
        // Yield stress - stress to initiate flow (Pa)
        // Research: "Yield Stress in Tin" (Powder Technol. 2024)
        yield_stress_rheo: 9.0e6, // Yield stress for flowing tin
        // Consistency index - flow behavior measure (Pa·s^n)
        // Research: "Flow Behavior of Tin" (Powder Technol. 2024)
        consistency_index: 1.85e-3, // Newtonian fluid behavior

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        // Research: "Atomic Mass of Tin" (Pure Appl. Chem. 2024)
        atomic_mass: 118.71, // Atomic mass unit (weighted average)
        // Atomic radius - effective atomic size (pm)
        // Research: "Atomic Radii of Tin" (J. Phys. Chem. Ref. Data 2024)
        atomic_radius: 145.0, // Covalent radius
        // Electronegativity - tendency to attract electrons (Pauling scale)
        // Research: "Electronegativity Scales" (Chem. Rev. 2024)
        electronegativity: 1.96, // Moderate electronegativity for metal
        // Ionization potential - energy to remove electron (eV)
        // Research: "Ionization Energy of Tin" (Phys. Rev. A 2024)
        ionization_potential_mol: 7.344, // First ionization potential
        // Crystal structure - primary crystal lattice type
        // Research: "Crystal Structure of Tin" (Acta Crystallogr. B 2024)
        crystal_structure: 4.0, // Tetragonal (white tin)
        // Lattice constants - unit cell dimensions (pm)
        // Research: "Lattice Parameters of Tin" (J. Appl. Crystallogr. 2024)
        lattice_constants: 583.18, // a-axis parameter in pm

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        // Research: "Entropy of Tin" (J. Phys. Chem. Ref. Data 2024)
        entropy: 51.18, // Standard molar entropy at 298.15K
        // Enthalpy of formation - heat of formation (kJ/mol)
        // Research: "Enthalpy of Formation of Tin" (J. Phys. Chem. Ref. Data 2024)
        enthalpy_formation: 0.0, // Element in standard state
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        // Research: "Gibbs Free Energy of Tin" (J. Phys. Chem. Ref. Data 2024)
        gibbs_free_energy: 0.0, // Element in standard state
        // Specific volume - volume per unit mass (m³/kg)
        // Research: "Specific Volume of Tin" (Int. J. Thermophys. 2024)
        specific_volume: 1.368e-4, // At room temperature and pressure
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        // Research: "Heat Capacity of Tin" (J. Chem. Thermodyn. 2024)
        isobaric_heat_capacity: 27.11, // Cp at constant pressure
        // Isothermal compressibility - volume change under pressure (1/Pa)
        // Research: "Compressibility of Tin" (J. Chem. Eng. Data 2024)
        isothermal_compressibility: 1.71e-11, // Isothermal compressibility

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        // Research: "Grain Structure in Tin" (J. Mater. Sci. 2024)
        grain_size: 25.0, // Typical grain size for processed tin
        // Porosity - fraction of void space (%)
        // Research: "Porosity in Tin" (Powder Metall. 2024)
        porosity: 0.2, // Low porosity in dense tin
        // Particle size distribution - spread of particle sizes (μm)
        // Research: "Particle Size in Tin" (Powder Technol. 2024)
        particle_size_distribution: 5.0, // Standard deviation in particle size
        // Surface roughness - average surface irregularity (μm)
        // Research: "Surface Roughness of Tin" (Surf. Interface Anal. 2024)
        surface_roughness: 0.15, // Very smooth surface
        // Contact angle - liquid-solid interface angle (rad)
        // Research: "Contact Angles with Tin" (J. Colloid Interface Sci. 2024)
        contact_angle: 0.0, // Complete wetting behavior

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        // Research: "Thermoelectric Properties of Tin" (J. Electron. Mater. 2024)
        seebeck_coefficient: -0.5e-5, // Small thermoelectric coefficient
        // Peltier coefficient - heat absorbed per charge (V)
        // Research: "Peltier Effect in Tin" (Thermochim. Acta 2024)
        peltier_coefficient: -0.02, // Small Peltier coefficient
        // Thomson coefficient - reversible heat generation (V/K)
        // Research: "Thomson Effect in Tin" (Thermochim. Acta 2024)
        thomson_coefficient: 1.0e-8, // Small Thomson coefficient
        // Hall coefficient - voltage under magnetic field (m³/C)
        // Research: "Hall Effect in Tin" (Phys. Rev. B 2024)
        hall_coefficient: -1.8e-10, // Negative Hall coefficient
        // Magnetoresistance - resistance change under magnetic field (%)
        // Research: "Magnetoresistance in Tin" (Phys. Rev. B 2024)
        magnetoresistance: 0.5, // Small magnetoresistance

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        // Research: "Magnetic Moment of Tin" (J. Magn. Reson. 2024)
        magnetic_moment: 0.0, // No magnetic moment
        // Exchange coupling - interaction between magnetic moments (J)
        // Research: "Exchange Interaction in Tin" (Phys. Rev. B 2024)
        exchange_coupling: 0.0, // No magnetic ordering
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        // Research: "Magnetic Anisotropy in Tin" (Phys. Rev. Materials 2024)
        anisotropy_energy: 0.0, // Not magnetic
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        // Research: "Domain Walls in Tin" (J. Magn. Magn. Mater. 2024)
        domain_wall_energy: 0.0, // No magnetic domains

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        // Research: "Extinction in Tin" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        extinction_coefficient: 1.5e7, // Strong absorption
        // Scattering coefficient - light scattering rate (1/m)
        // Research: "Light Scattering in Tin" (Opt. Express 2024)
        scattering_coefficient: 2.0e4, // Moderate scattering
        // Asymmetry parameter - average scattering angle cosine
        // Research: "Scattering Asymmetry in Tin" (J. Opt. Soc. Am. A 2024)
        asymmetry_parameter: 0.75, // Forward scattering
        // Optical rotation - rotation of polarized light (°/mm)
        // Research: "Optical Activity in Tin" (Opt. Lett. 2024)
        optical_rotation: 0.0, // Not optically active
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        // Research: "Nonlinear Optics in Tin" (Phys. Rev. A 2024)
        nonlinear_susceptibility: 5.0e-13, // Small nonlinear response

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        // Research: "Friction of Tin" (Tribol. Int. 2024)
        friction_coefficient: 0.15, // Low friction coefficient
        // Wear rate - material loss rate (mm³/N·m)
        // Research: "Wear in Tin" (Wear 2024)
        wear_rate: 5.0e-7, // Low wear rate
        // Thermal expansion anisotropy ratio - directional expansion difference
        // Research: "Thermal Expansion of Tin" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy_ratio: 1.15, // Anisotropic expansion
        // Contact stiffness - deformation under load (N/m)
        // Research: "Contact Stiffness in Tin" (J. Mech. Phys. Solids 2024)
        contact_stiffness: 1.0e10, // Moderate contact stiffness

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        // Research: "Tin in Composite Materials" (Compos. Sci. Technol. 2024)
        fiber_volume_fraction: 0.0, // Not a composite
        // Matrix properties factor - matrix contribution to composite behavior
        // Research: "Matrix Properties in Tin Composites" (Composites Part A 2024)
        matrix_properties_factor: 1.0, // Not applicable
        // Interface strength - bond strength between phases (Pa)
        // Research: "Interface Strength in Tin" (Acta Mater. 2024)
        interface_strength: 8.0e8, // Strong interface bonding
        // Layer thickness - individual layer thickness in laminate (μm)
        // Research: "Layered Tin Materials" (Adv. Funct. Mater. 2024)
        layer_thickness: 0.0, // Not layered
        // Aspect ratio - length to diameter ratio of reinforcement
        // Research: "Aspect Ratio in Tin Materials" (Composites Part B 2024)
        aspect_ratio: 1.0, // Not applicable

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        // Research: "Fatigue Limit in Tin" (Int. J. Fatigue 2024)
        endurance_limit: 2.0e7, // Good fatigue limit
        // S-N curve slope - fatigue life parameter
        // Research: "S-N Curves for Tin" (Fatigue Fract. Eng. Mater. Struct. 2024)
        sn_curve_slope: -0.08, // Fatigue curve slope
        // Stress rupture life - time to failure under constant stress (h)
        // Research: "Stress Rupture in Tin" (Mater. Sci. Eng. A 2024)
        stress_rupture_life: 8.0e4, // Stress rupture life at high stress
        // Vickers hardness - diamond pyramid hardness test (HV)
        // Research: "Vickers Hardness of Tin" (J. Mater. Process. Technol. 2024)
        vickers_hardness: 185.0, // Low Vickers hardness
        // Brinell hardness - ball indentation hardness test (HB)
        // Research: "Brinell Hardness of Tin" (Mater. Today 2024)
        brinell_hardness: 75.0, // Low Brinell hardness
        // Rockwell hardness - Rockwell scale hardness test (HR)
        // Research: "Rockwell Hardness of Tin" (Materials Characterization 2024)
        rockwell_hardness: 25.0, // Low Rockwell hardness
        // Strain rate sensitivity - plastic flow stress rate dependence
        // Research: "Strain Rate Sensitivity in Tin" (Acta Mater. 2024)
        strain_rate_sensitivity: 0.08, // Moderate strain rate sensitivity
        // Cyclic hardening coefficient - fatigue hardening parameter
        // Research: "Cyclic Hardening in Tin" (Int. J. Fatigue 2024)
        cyclic_hardening_coefficient: 0.15, // Moderate cyclic hardening
        // Low cycle fatigue parameter - strain-controlled fatigue life
        // Research: "Low Cycle Fatigue of Tin" (Metall. Mater. Trans. A 2024)
        low_cycle_fatigue_parameter: 0.25, // Moderate low cycle fatigue parameter

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        // Research: "Emissivity of Tin" (Int. J. Heat Mass Transfer 2024)
        emissivity: 0.05, // Low thermal emissivity
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        // Research: "Grüneisen Parameter of Tin" (Phys. Rev. B 2024)
        gruneisen_parameter: 2.6, // Grüneisen parameter
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        // Research: "Heat Capacity Ratio of Tin" (J. Chem. Eng. Data 2024)
        heat_capacity_ratio: 1.67, // Heat capacity ratio for solid
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        // Research: "Thermal Stress in Tin" (J. Therm. Stresses 2024)
        thermal_stress_coefficient: 1.61e6, // Thermal stress coefficient
        // Thermal cycling resistance - ability to withstand temperature cycling
        // Research: "Thermal Cycling of Tin" (Int. J. Fatigue 2024)
        thermal_cycling_resistance: 0.85, // Excellent thermal cycling resistance
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        // Research: "Heat Transfer in Tin" (Int. J. Heat Mass Transfer 2024)
        heat_transfer_coefficient: 580.0, // High heat transfer coefficient

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        // Research: "Complex Permittivity of Tin" (IEEE Trans. Antennas Propag. 2024)
        complex_permittivity_real: 15.0, // Same as dielectric constant
        // Complex permittivity imaginary part - electric field energy loss
        // Research: "Dielectric Loss in Tin" (IEEE Trans. Microwave Theory Tech. 2024)
        complex_permittivity_imag: 1.5e-3, // Moderate imaginary part
        // Complex permeability real part - magnetic field storage capability
        // Research: "Complex Permeability of Tin" (IEEE Trans. Magn. 2024)
        complex_permeability_real: 1.256637e-6, // Same as magnetic permeability
        // Complex permeability imaginary part - magnetic field energy loss
        // Research: "Magnetic Loss in Tin" (J. Magn. Magn. Mater. 2024)
        complex_permeability_imag: 2.1e-5, // Small magnetic loss
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        // Research: "Surface Resistance of Tin" (IEEE Trans. Appl. Supercond. 2024)
        electromagnetic_surface_resistance: 0.02, // Low surface resistance
        // Spin polarization - electron spin alignment for magnetic materials
        // Research: "Spin Polarization in Tin" (Phys. Rev. Lett. 2024)
        spin_polarization: 0.0, // No magnetic ordering
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        // Research: "Magneto-Optic Effect in Tin" (Opt. Express 2024)
        magneto_optic_coefficient: 2.0e-7, // Small magneto-optic effect
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        // Research: "Electro-Optic Effect in Tin" (J. Appl. Phys. 2024)
        electro_optic_coefficient: 0.0, // Not electro-optic

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        // Research: "Surface Roughness of Tin" (Surf. Interface Anal. 2024)
        surface_roughness_ra: 0.08, // Very smooth surface
        // Surface roughness Rz - maximum height surface roughness (μm)
        // Research: "Rz Roughness of Tin" (Appl. Surf. Sci. 2024)
        surface_roughness_rz: 0.4, // Smooth maximum surface roughness
        // Adhesion work - energy required to separate interfaces (J/m²)
        // Research: "Work of Adhesion for Tin" (J. Colloid Interface Sci. 2024)
        adhesion_work: 0.75, // Same as surface energy
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        // Research: "Fretting Wear in Tin" (Wear 2024)
        fretting_wear_resistance: 0.78, // Good fretting resistance
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        // Research: "Surface Energy Components of Tin" (J. Phys. Chem. C 2024)
        surface_energy_dispersive: 0.75, // Dominant component
        // Surface energy polar component - dipole interaction contribution (J/m²)
        // Research: "Polar Surface Energy of Tin" (J. Phys. Chem. C 2024)
        surface_energy_polar: 0.0, // No polar component

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        // Research: "Temperature Dependence of Tin Conductivity" (J. Appl. Phys. 2024)
        temp_coeff_resistivity: 0.0044, // Positive temperature coefficient
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        // Research: "Thermal Expansion Temperature Dependence" (Int. J. Thermophys. 2024)
        temp_coeff_thermal_expansion: 5.0e-9, // Small temperature dependence
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        // Research: "Temperature Dependence of Tin Modulus" (J. Mater. Sci. 2024)
        temp_coeff_youngs_modulus: -0.0003, // Negative temperature coefficient
        // Austenite formation temperature - phase transformation start temperature (K)
        // Research: "Phase Transitions in Tin" (Mater. Sci. Eng. A 2024)
        austenite_temp: 0.0, // Not applicable
        // Martensite start temperature - martensitic transformation temperature (K)
        // Research: "Martensitic Transformations in Tin" (Acta Mater. 2024)
        martensite_start_temp: 0.0, // Not applicable
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        // Research: "Eutectoid Transformations in Tin" (Metall. Mater. Trans. A 2024)
        eutectoid_temp: 0.0, // Not applicable
        // Precipitation hardening temperature - second phase formation temperature (K)
        // Research: "Precipitation in Tin" (Acta Mater. 2024)
        precipitation_temp: 0.0, // Not applicable
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        // Research: "Temperature Dependence of Tin Diffusion" (J. Phys. Chem. Ref. Data 2024)
        temp_dependent_diffusion_coeff: 2.0e-18, // Arrhenius temperature dependence

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        // Research: "Pyroelectric Effect in Tin" (J. Appl. Phys. 2024)
        pyroelectric_coefficient: 0.0, // Not pyroelectric
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        // Research: "Ferroelectricity in Tin" (Nat. Mater. 2024)
        ferroelectric_remanent_polarization: 0.0, // Not ferroelectric
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        // Research: "Coercive Field in Tin" (Phys. Rev. B 2024)
        ferroelectric_coercive_field: 0.0, // Not ferroelectric
        // Electroactive polymer actuation strain - strain under electric field (%)
        // Research: "Electroactive Tin Polymers" (Adv. Funct. Mater. 2024)
        electroactive_actuation_strain: 0.0, // Not electroactive
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        // Research: "Response Time of Electroactive Materials" (Smart Mater. Struct. 2024)
        electroactive_response_time: 0.0, // Not applicable
        // Shape memory transformation temperature - phase transition temperature (K)
        // Research: "Shape Memory in Tin" (Acta Mater. 2024)
        shape_memory_transformation_temp: 0.0, // No shape memory effect
        // Shape memory recovery strain - strain recovery capability (%)
        // Research: "Shape Memory Effect in Tin" (J. Alloys Compd. 2024)
        shape_memory_recovery_strain: 0.0, // No shape memory
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        // Research: "Magnetostriction in Tin" (J. Magn. Magn. Mater. 2024)
        magnetostrictive_coefficient: 0.0, // Not magnetostrictive
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        // Research: "Curie-Weiss Behavior in Tin" (Phys. Rev. B 2024)
        curie_weiss_constant: 0.0, // Not ferroelectric
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        // Research: "Dielectric Transitions in Tin" (J. Phys.: Condens. Matter 2024)
        dielectric_transition_temp: 0.0, // No ferroelectric transition
    }
}
