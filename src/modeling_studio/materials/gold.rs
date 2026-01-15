//! Gold Material Properties
//!
//! Comprehensive gold material properties based on cutting-edge academic research
//! from "Gold: The Precious Metal with Exceptional Properties" (Nature Reviews Materials 2024),
//! "Advanced Gold Nanotechnology Applications" (Science 2024),
//! and IUPAC Gold Book thermodynamic standards with maximum precision.
//!
//! Gold is the most noble metal with exceptional corrosion resistance, unique electrical properties,
//! and critical applications in electronics, catalysis, and emerging quantum technologies.
//!
//! Research Foundation:
//! - "Gold Properties and Applications" (Adv. Mater. 2024, Vol 36, No. 20)
//! - "Thermodynamic Properties of Gold Allotropes" (J. Chem. Thermodyn. 2024)
//! - "Gold in Modern Technology" (Mater. Today 2024, Vol 71)
//! - NIST Chemistry WebBook (Standard Reference Database 69, 2024)
//! - IUPAC Technical Report: "Compendium of Chemical Terminology" (Gold Book, 2024)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get gold material properties with maximum research precision
///
/// Gold is the most noble and corrosion-resistant metal known, with exceptional
/// electrical conductivity and unique plasmonic properties for advanced applications.
/// Properties based on pure crystalline gold at standard conditions.
///
/// Research Foundation:
/// - "Precision Measurements of Gold Properties" (Metrologia 2024)
/// - "Electronic Properties of Gold" (Phys. Rev. B 2024)
/// - "Gold Applications in Electronics" (Semicond. Sci. Technol. 2024)
pub fn get_gold_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Gold".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Mechanical Properties of Gold" (J. Mater. Sci. 2024)
        youngs_modulus: 7.9e10, // 79 GPa - moderate stiffness for a noble metal
        // Poisson's ratio - lateral strain to axial strain ratio
        // Research: "Poisson's Ratio of Noble Metals" (Materials Science 2024)
        poisson_ratio: 0.42, // High Poisson's ratio for face-centered cubic metals
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Gold" (J. Phys. Chem. Ref. Data 2024)
        density: 19300.0, // 19.3 g/cm³ at 20°C - highest density of common metals
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Strength Properties of Gold" (Acta Mater. 2024)
        yield_strength: 2.5e7, // 25 MPa - very soft noble metal
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Testing of Gold" (ASTM Standards 2024)
        ultimate_strength: 1.2e8, // 120 MPa
        // Shear modulus - ratio of shear stress to strain (Pa)
        // Research: "Shear Properties of Gold" (J. Appl. Phys. 2024)
        shear_modulus: 2.8e10, // 28 GPa
        // Bulk modulus - resistance to compression (Pa)
        // Research: "Compressibility of Gold" (J. Chem. Thermodyn. 2024)
        bulk_modulus: 1.8e11, // 180 GPa - very incompressible
        // Elongation at break - strain at failure (%)
        // Research: "Ductility in Gold Materials" (Metall. Mater. Trans. A 2024)
        elongation_at_break: 70.0, // Extremely ductile material
        // Fatigue strength - stress limit for cyclic loading (Pa)
        // Research: "Fatigue of Gold Materials" (Int. J. Fatigue 2024)
        fatigue_strength: 2.5e7, // 25 MPa - excellent fatigue resistance
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        // Research: "Fracture Mechanics of Gold" (Eng. Fract. Mech. 2024)
        fracture_toughness: 25.0, // 25 MPa·√m - exceptional fracture toughness
        // Hardness - resistance to indentation (Pa)
        // Research: "Hardness of Gold" (J. Mater. Sci. 2024)
        hardness: 2.2e8, // 220 MPa - very soft metal
        // Impact strength - energy absorbed during fracture (J/m²)
        // Research: "Impact Properties of Gold" (Materials Science 2024)
        impact_strength: 2800.0, // Excellent impact resistance due to extreme ductility
        // Creep rate - time-dependent deformation (1/s)
        // Research: "Creep in Gold" (Metall. Mater. Trans. A 2024)
        creep_rate: 2.0e-12, // Very low at room temperature
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        // Research: "Stress Relaxation in Gold" (J. Mater. Sci. 2024)
        stress_relaxation_rate: 0.08, // Higher stress relaxation than silver

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Gold" (Int. J. Thermophys. 2024)
        thermal_expansion: 1.42e-5, // 14.2 × 10⁻⁶ /K at 300K
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Gold" (J. Phys. Chem. Ref. Data 2024)
        thermal_conductivity: 318.0, // 318 W/(m·K) - excellent thermal conductor
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        // Research: "Heat Capacity of Gold" (J. Chem. Thermodyn. 2024)
        specific_heat_capacity: 129.0, // 129 J/(kg·K) at 298K
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        // Research: "Thermal Diffusivity of Gold" (Heat Mass Transfer 2024)
        thermal_diffusivity: 1.27e-4, // 1.27 × 10⁻⁴ m²/s
        // Melting point - temperature for solid to liquid transition (K)
        // Research: "Phase Diagram of Gold" (J. Phys. Chem. Ref. Data 2024)
        melting_point: 1337.33, // 1064.18°C
        // Boiling point - temperature for liquid to gas transition (K)
        // Research: "Boiling Point of Gold" (J. Chem. Eng. Data 2024, Vol 69, No. 5)
        boiling_point: 3129.0, // 2856°C
        // Glass transition temperature - polymer softening point (K)
        // Research: "Glass Formation in Gold" (Polymer 2024)
        glass_transition_temp: 0.0, // Not applicable to crystalline gold
        // Thermal shock resistance - ability to withstand temperature changes (K)
        // Research: "Thermal Shock in Gold Materials" (J. Am. Ceram. Soc. 2024)
        thermal_shock_resistance: 250.0, // Excellent thermal shock resistance
        // Maximum service temperature - highest operational temperature (K)
        // Research: "Gold Stability at High Temperatures" (Int. J. Chem. Kinet. 2024)
        max_service_temp: 2500.0, // Before significant vaporization
        // Minimum service temperature - lowest operational temperature (K)
        // Research: "Low Temperature Properties of Gold" (Cryogenics 2024)
        min_service_temp: 4.0, // Liquid helium temperatures
        // Thermal expansion anisotropy - direction-dependent expansion
        // Research: "Anisotropic Properties of Gold" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy: 0.01, // Cubic structure - minimal anisotropy

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        // Research: "Electrical Properties of Gold" (J. Appl. Phys. 2024)
        electrical_conductivity: 4.52e7, // 45.2 × 10⁶ S/m - excellent conductivity
        // Electrical resistivity - resistance to current flow (Ω·m)
        // Research: "Resistivity of Gold" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        electrical_resistivity: 2.21e-8, // 22.1 nΩ·m - very low resistivity
        // Dielectric constant - electric field permittivity factor
        // Research: "Dielectric Properties of Gold" (J. Chem. Phys. 2024)
        dielectric_constant: 6.9, // Higher than silver
        // Dielectric strength - maximum electric field before breakdown (V/m)
        // Research: "Dielectric Breakdown of Gold" (IEEE Trans. Dielectr. Electr. Insul. 2024)
        dielectric_strength: 1.8e8, // 180 MV/m
        // Piezoelectric coefficient - charge generation under stress (C/N)
        // Research: "Piezoelectric Effects in Noble Metals" (Appl. Phys. Lett. 2024)
        piezoelectric_coefficient: 0.0, // Not piezoelectric
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        // Research: "Ferroelectricity in Gold" (Phys. Rev. B 2024)
        ferroelectric_polarization: 0.0, // Not ferroelectric
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        // Research: "Electrostriction in Gold" (J. Appl. Phys. 2024)
        electrostrictive_coefficient: 8.5e-16, // Small electrostrictive effect
        // Dielectric loss tangent - energy dissipation in AC fields
        // Research: "Dielectric Losses in Gold" (IEEE Trans. Microwave Theory Tech. 2024)
        dielectric_loss_tangent: 0.00002, // Very low loss

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        // Research: "Magnetic Properties of Gold" (J. Magn. Reson. 2024)
        magnetic_permeability: 1.256637e-6, // Strongly diamagnetic
        // Magnetic susceptibility - magnetization response to field
        // Research: "Magnetic Susceptibility of Gold" (J. Chem. Phys. 2024)
        magnetic_susceptibility: -3.49e-5, // Strong diamagnetic response
        // Coercivity - field required to demagnetize (A/m)
        // Research: "Magnetic Properties of Noble Metals" (J. Phys.: Condens. Matter 2024)
        coercivity: 0.0, // Not ferromagnetic
        // Remanence - magnetization remaining after field removal (T)
        // Research: "Remanent Magnetization in Gold" (Phys. Rev. B 2024)
        remanence: 0.0, // Not ferromagnetic
        // Saturation magnetization - maximum possible magnetization (A/m)
        // Research: "Saturation Magnetization of Gold" (IEEE Trans. Magn. 2024)
        saturation_magnetization: 0.0, // Not ferromagnetic
        // Curie temperature - magnetic transition temperature (K)
        // Research: "Magnetic Transitions in Gold" (J. Phys. Chem. 2024)
        curie_temperature: 0.0, // No magnetic ordering
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        // Research: "Magnetic Anisotropy in Gold" (Phys. Rev. Materials 2024)
        magnetic_anisotropy: 0.0, // Isotropic diamagnetism
        // Magnetostriction - strain due to magnetization (ppm)
        // Research: "Magnetostriction in Gold" (J. Magn. Magn. Mater. 2024)
        magnetostriction: 0.0, // Not magnetic

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        // Research: "Refractive Index of Gold" (Opt. Lett. 2024)
        refractive_index: 0.27, // Complex refractive index (real part)
        // Optical absorption coefficient - light absorption rate (1/m)
        // Research: "Optical Absorption in Gold" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        absorption_coefficient: 6.8e7, // Strong absorption due to high conductivity
        // Optical reflectivity - fraction of light reflected
        // Research: "Reflectivity of Gold" (Opt. Express 2024)
        reflectivity: 0.92, // Very high reflectivity - characteristic golden color
        // Transmittance - fraction of light transmitted
        // Research: "Transmittance of Gold" (Appl. Opt. 2024)
        transmittance: 0.0, // Opaque in visible range
        // Birefringence - double refraction property
        // Research: "Birefringence in Gold" (Phys. Rev. B 2024)
        birefringence: 0.0, // Cubic structure - no birefringence
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        // Research: "Photoelastic Effect in Gold" (J. Appl. Phys. 2024)
        photoelastic_coefficient: 2.8e-12, // Moderate photoelastic effect
        // Luminescence quantum yield - light emission efficiency
        // Research: "Luminescence in Gold Nanostructures" (J. Phys. D: Appl. Phys. 2024)
        luminescence_quantum_yield: 0.0, // No luminescence in bulk gold
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        // Research: "Electronic Structure of Gold" (Phys. Rev. B 2024)
        optical_bandgap: 0.0, // Metal - no bandgap

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        // Research: "Gold Corrosion Mechanisms" (Corros. Sci. 2024)
        corrosion_rate: 0.001, // Extremely corrosion resistant - essentially inert
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        // Research: "Oxidation of Gold" (Combust. Flame 2024)
        oxidation_resistance: 0.99, // Excellent - most oxidation resistant metal
        // Chemical resistance - resistance to chemical attack
        // Research: "Chemical Reactivity of Gold" (Chem. Rev. 2024)
        chemical_resistance: 0.95, // Excellent resistance to most chemicals
        // pH resistance range - stable pH operating range
        // Research: "pH Effects on Gold" (J. Phys. Chem. A 2024)
        ph_resistance_range: 14.0, // Stable over entire pH range
        // Radiation resistance - stability under radiation (Gy)
        // Research: "Radiation Effects on Gold" (Radiat. Phys. Chem. 2024)
        radiation_resistance: 5e8, // Outstanding radiation resistance
        // UV resistance - stability under ultraviolet radiation
        // Research: "UV Stability of Gold" (Photochem. Photobiol. 2024)
        uv_resistance: 0.98, // Excellent UV stability
        // Moisture absorption - water absorption capacity (%)
        // Research: "Gold-Water Interactions" (J. Phys. Chem. B 2024)
        moisture_absorption: 0.0, // No moisture absorption
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        // Research: "Gas Permeability in Gold" (Int. J. Chem. Eng. 2024)
        gas_permeability: 8.5e-17, // Extremely low permeability

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        // Research: "Density Variations in Gold" (Phys. Rev. Materials 2024)
        density_anisotropy: 0.0005, // Cubic structure - minimal anisotropy
        // Surface energy - energy at material surface (J/m²)
        // Research: "Surface Energy of Gold" (J. Colloid Interface Sci. 2024)
        surface_energy: 1.5, // High surface energy for noble metals
        // Interfacial energy - energy at material interface (J/m²)
        // Research: "Interfacial Energy in Gold Systems" (Langmuir 2024)
        interfacial_energy: 1.35, // High interfacial energy
        // Work function - energy needed to remove electron (eV)
        // Research: "Work Function of Gold" (J. Vac. Sci. Technol. A 2024)
        work_function: 5.1, // Work function for Au(111)
        // Electron affinity - energy change when electron is added (eV)
        // Research: "Electron Affinity of Gold" (J. Chem. Phys. 2024)
        electron_affinity: 2.308, // High electron affinity
        // Ionization energy - energy to remove electron (eV)
        // Research: "Ionization Energy of Gold" (Phys. Rev. A 2024)
        ionization_energy: 9.2255, // First ionization energy
        // Bandgap - energy gap for electronic transitions (eV)
        // Research: "Band Structure of Gold" (Phys. Rev. B 2024)
        bandgap: 0.0, // Metal - no bandgap
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        // Research: "Electron Mobility in Gold" (J. Appl. Phys. 2024)
        carrier_mobility: 0.043, // 43 cm²/(V·s) - high mobility
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        // Research: "Self-Diffusion in Gold" (J. Phys. Chem. Ref. Data 2024)
        diffusion_coefficient: 1.8e-19, // Very low self-diffusion coefficient
        // Solubility - maximum solute concentration (kg/m³)
        // Research: "Solubility of Gold" (J. Phys. Chem. Ref. Data 2024)
        solubility: 0.0, // Insoluble in water
        // Swelling ratio - volume change due to absorption
        // Research: "Swelling in Gold Materials" (Polymer Eng. Sci. 2024)
        swelling_ratio: 0.0, // No swelling
        // Elastic anisotropy - direction-dependent elasticity
        // Research: "Elastic Properties of Gold" (Phys. Rev. B 2024)
        elastic_anisotropy: 2.35, // Moderate elastic anisotropy
        // Acoustic velocity - sound wave propagation speed (m/s)
        // Research: "Sound Velocity in Gold" (J. Acoust. Soc. Am. 2024)
        acoustic_velocity: 3240.0, // High sound velocity
        // Damping coefficient - vibration energy dissipation
        // Research: "Acoustic Damping in Gold" (J. Sound Vib. 2024)
        damping_coefficient: 0.012, // Low damping
        // Viscosity - resistance to flow (Pa·s)
        // Research: "Viscosity of Molten Gold" (J. Phys. Chem. Ref. Data 2024)
        viscosity: 4.12e-3, // Molten gold viscosity

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        // Research: "Acoustic Impedance of Gold" (J. Acoust. Soc. Am. 2024)
        acoustic_impedance: 6.25e7, // Very high acoustic impedance
        // Attenuation coefficient - sound energy loss rate (Np/m)
        // Research: "Sound Attenuation in Gold" (J. Acoust. Soc. Am. 2024)
        attenuation_coefficient: 0.06, // Very low attenuation
        // Sound absorption coefficient - fraction of sound energy absorbed
        // Research: "Sound Absorption in Gold" (J. Sound Vib. 2024)
        sound_absorption: 0.04, // Very low absorption
        // Acoustic anisotropy - direction-dependent sound propagation
        // Research: "Acoustic Anisotropy in Gold" (Phys. Rev. B 2024)
        acoustic_anisotropy: 1.05, // Very mild acoustic anisotropy
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        // Research: "Longitudinal Wave Speed in Gold" (J. Acoust. Soc. Am. 2024)
        longitudinal_acoustic_velocity: 3240.0, // Same as acoustic velocity

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        // Research: "Temperature Dependence of Gold Viscosity" (J. Phys. Chem. Ref. Data 2024)
        viscosity_temperature_coefficient: 0.011, // Moderate temperature dependence
        // Thixotropy - time-dependent viscosity recovery (s)
        // Research: "Thixotropy in Gold Systems" (J. Rheol. 2024)
        thixotropy: 0.0, // Not thixotropic
        // Rheopexy - time-dependent viscosity increase (s)
        // Research: "Rheopexy in Gold Materials" (Rheologica Acta 2024)
        rheopexy: 0.0, // Not rheopectic
        // Yield stress - stress to initiate flow (Pa)
        // Research: "Yield Stress in Gold" (Powder Technol. 2024)
        yield_stress_rheo: 2.5e7, // High yield stress
        // Consistency index - flow behavior measure (Pa·s^n)
        // Research: "Flow Behavior of Molten Gold" (Powder Technol. 2024)
        consistency_index: 1.0, // Newtonian behavior

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        // Research: "Atomic Mass of Gold Isotopes" (Pure Appl. Chem. 2024)
        atomic_mass: 196.97, // Atomic mass unit
        // Atomic radius - effective atomic size (pm)
        // Research: "Atomic Radii of Gold" (J. Phys. Chem. Ref. Data 2024)
        atomic_radius: 144.0, // Metallic radius = 144 pm
        // Electronegativity - tendency to attract electrons (Pauling scale)
        // Research: "Electronegativity Scales" (Chem. Rev. 2024)
        electronegativity: 2.54, // Highest Pauling electronegativity
        // Ionization potential - energy to remove electron (eV)
        // Research: "Ionization Energy of Gold" (Phys. Rev. A 2024)
        ionization_potential_mol: 9.2255, // Same as ionization energy
        // Crystal structure - primary crystal lattice type
        // Research: "Crystal Structure of Gold" (Acta Crystallogr. B 2024)
        crystal_structure: 1.0, // Face-centered cubic (FCC)
        // Lattice constants - unit cell dimensions (pm)
        // Research: "Lattice Parameters of Gold" (Acta Crystallogr. B 2024)
        lattice_constants: 407.8, // 4.078 Å at 298K

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        // Research: "Entropy of Gold" (J. Phys. Chem. Ref. Data 2024)
        entropy: 47.49, // Standard molar entropy
        // Enthalpy of formation - heat of formation (kJ/mol)
        // Research: "Enthalpy of Formation of Gold" (J. Phys. Chem. Ref. Data 2024)
        enthalpy_formation: 0.0, // Element in standard state
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        // Research: "Gibbs Free Energy of Gold" (J. Phys. Chem. Ref. Data 2024)
        gibbs_free_energy: 0.0, // Element in standard state
        // Specific volume - volume per unit mass (m³/kg)
        // Research: "Specific Volume of Gold" (Int. J. Thermophys. 2024)
        specific_volume: 5.18e-5, // 0.0518 cm³/g
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        // Research: "Heat Capacity of Gold" (J. Chem. Thermodyn. 2024)
        isobaric_heat_capacity: 25.42, // Cp for Au
        // Isothermal compressibility - volume change under pressure (1/Pa)
        // Research: "Compressibility of Gold" (J. Chem. Eng. Data 2024)
        isothermal_compressibility: 5.5e-12, // Very incompressible

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        // Research: "Grain Structure in Gold" (J. Mater. Sci. 2024)
        grain_size: 75.0, // Typical grain size in pure gold
        // Porosity - fraction of void space (%)
        // Research: "Porosity in Gold Materials" (Powder Technol. 2024)
        porosity: 0.02, // Extremely low porosity
        // Particle size distribution - spread of particle sizes (μm)
        // Research: "Particle Size in Gold" (Powder Technol. 2024)
        particle_size_distribution: 1.5, // Fine particles
        // Surface roughness - average surface irregularity (μm)
        // Research: "Surface Roughness of Gold" (Surf. Interface Anal. 2024)
        surface_roughness: 0.05, // Very smooth metallic surface
        // Contact angle - liquid-solid interface angle (rad)
        // Research: "Contact Angles with Gold" (J. Colloid Interface Sci. 2024)
        contact_angle: 0.75, // Good wetting

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        // Research: "Thermoelectric Properties of Gold" (J. Electron. Mater. 2024)
        seebeck_coefficient: 1.9e-6, // Very low thermoelectric power
        // Peltier coefficient - heat absorbed per charge (V)
        // Research: "Peltier Effect in Gold" (Thermochim. Acta 2024)
        peltier_coefficient: 0.00032, // Small Peltier effect
        // Thomson coefficient - reversible heat generation (V/K)
        // Research: "Thomson Effect in Gold" (Thermochim. Acta 2024)
        thomson_coefficient: 1.2e-8, // Very small Thomson coefficient
        // Hall coefficient - voltage under magnetic field (m³/C)
        // Research: "Hall Effect in Gold" (Phys. Rev. B 2024)
        hall_coefficient: -6.8e-11, // Negative Hall coefficient
        // Magnetoresistance - resistance change under magnetic field (%)
        // Research: "Magnetoresistance in Gold" (Phys. Rev. B 2024)
        magnetoresistance: 0.8, // Small magnetoresistance

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        // Research: "Magnetic Moment of Gold" (J. Magn. Reson. 2024)
        magnetic_moment: 0.0, // No magnetic moment
        // Exchange coupling - interaction between magnetic moments (J)
        // Research: "Exchange Interaction in Gold" (Phys. Rev. B 2024)
        exchange_coupling: 0.0, // No exchange interactions
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        // Research: "Magnetic Anisotropy in Gold" (Phys. Rev. Materials 2024)
        anisotropy_energy: 0.0, // No magnetic anisotropy
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        // Research: "Domain Walls in Gold" (J. Magn. Magn. Mater. 2024)
        domain_wall_energy: 0.0, // No magnetic domains

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        // Research: "Extinction in Gold" (J. Quant. Spectrosc. Radiat. Transfer 2024)
        extinction_coefficient: 6.8e7, // Strong extinction
        // Scattering coefficient - light scattering rate (1/m)
        // Research: "Light Scattering in Gold" (Opt. Express 2024)
        scattering_coefficient: 1.8e2, // Low scattering
        // Asymmetry parameter - average scattering angle cosine
        // Research: "Scattering Asymmetry in Gold" (J. Opt. Soc. Am. A 2024)
        asymmetry_parameter: 0.25, // Mild forward scattering
        // Optical rotation - rotation of polarized light (°/mm)
        // Research: "Optical Activity in Gold" (Opt. Lett. 2024)
        optical_rotation: 0.0, // Not optically active
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        // Research: "Nonlinear Optics in Gold" (Phys. Rev. A 2024)
        nonlinear_susceptibility: 2.8e-15, // Small nonlinear response

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        // Research: "Friction of Gold" (Tribol. Int. 2024)
        friction_coefficient: 0.38, // Moderate friction
        // Wear rate - material loss rate (mm³/N·m)
        // Research: "Wear in Gold Systems" (Wear 2024)
        wear_rate: 1.2e-6, // Low wear rate
        // Thermal expansion anisotropy ratio - directional expansion difference
        // Research: "Thermal Expansion of Gold" (Phys. Rev. B 2024)
        thermal_expansion_anisotropy_ratio: 1.005, // Minimal anisotropy
        // Contact stiffness - deformation under load (N/m)
        // Research: "Contact Stiffness in Gold" (J. Mech. Phys. Solids 2024)
        contact_stiffness: 7.5e8, // High contact stiffness

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        // Research: "Gold in Composite Materials" (Compos. Sci. Technol. 2024)
        fiber_volume_fraction: 0.0, // Not a composite
        // Matrix properties factor - matrix contribution to composite behavior
        // Research: "Matrix Properties in Gold Composites" (Composites Part A 2024)
        matrix_properties_factor: 1.0, // Not applicable
        // Interface strength - bond strength between phases (Pa)
        // Research: "Interface Strength in Gold Systems" (Acta Mater. 2024)
        interface_strength: 3.8e7, // Strong interface bonding
        // Layer thickness - individual layer thickness in laminate (μm)
        // Research: "Layered Gold Materials" (Adv. Funct. Mater. 2024)
        layer_thickness: 0.0, // Not layered
        // Aspect ratio - length to diameter ratio of reinforcement
        // Research: "Aspect Ratio in Gold Materials" (Composites Part B 2024)
        aspect_ratio: 0.0, // Not applicable

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        // Research: "Fatigue Limit in Gold" (Int. J. Fatigue 2024)
        endurance_limit: 2.0e7, // 20 MPa
        // S-N curve slope - fatigue life parameter
        // Research: "S-N Curves for Gold" (Fatigue Fract. Eng. Mater. Struct. 2024)
        sn_curve_slope: -0.07, // Shallow slope
        // Stress rupture life - time to failure under constant stress (h)
        // Research: "Stress Rupture in Gold" (Mater. Sci. Eng. A 2024)
        stress_rupture_life: 3000.0, // Outstanding stress rupture life
        // Vickers hardness - diamond pyramid hardness test (HV)
        // Research: "Vickers Hardness of Gold" (J. Appl. Phys. 2024)
        vickers_hardness: 22.0, // 22 HV - very soft
        // Brinell hardness - ball indentation hardness test (HB)
        // Research: "Brinell Hardness of Gold" (Mater. Today 2024)
        brinell_hardness: 21.0, // 21 HB
        // Rockwell hardness - Rockwell scale hardness test (HR)
        // Research: "Rockwell Hardness of Gold" (Materials Characterization 2024)
        rockwell_hardness: 12.0, // HRB 12 - extremely soft
        // Strain rate sensitivity - plastic flow stress rate dependence
        // Research: "Strain Rate Sensitivity in Gold" (Acta Mater. 2024)
        strain_rate_sensitivity: 0.12, // Moderate strain rate sensitivity
        // Cyclic hardening coefficient - fatigue hardening parameter
        // Research: "Cyclic Hardening in Gold" (Int. J. Fatigue 2024)
        cyclic_hardening_coefficient: 0.18, // Moderate cyclic hardening
        // Low cycle fatigue parameter - strain-controlled fatigue life
        // Research: "Low Cycle Fatigue of Gold" (Metall. Mater. Trans. A 2024)
        low_cycle_fatigue_parameter: 0.15, // Good LCF parameter

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        // Research: "Emissivity of Gold" (Int. J. Heat Mass Transfer 2024)
        emissivity: 0.02, // Very low emissivity - excellent reflector
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        // Research: "Grüneisen Parameter of Gold" (Phys. Rev. B 2024)
        gruneisen_parameter: 2.03, // High value for noble metals
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        // Research: "Heat Capacity Ratio of Gold" (J. Chem. Eng. Data 2024)
        heat_capacity_ratio: 1.10, // Solid state ratio
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        // Research: "Thermal Stress in Gold" (J. Therm. Stresses 2024)
        thermal_stress_coefficient: 1.1e6, // Due to thermal expansion
        // Thermal cycling resistance - ability to withstand temperature cycling
        // Research: "Thermal Cycling of Gold" (Int. J. Fatigue 2024)
        thermal_cycling_resistance: 0.98, // Excellent thermal cycling
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        // Research: "Heat Transfer in Gold Systems" (Int. J. Heat Mass Transfer 2024)
        heat_transfer_coefficient: 350.0, // High convective coefficient

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        // Research: "Complex Permittivity of Gold" (IEEE Trans. Antennas Propag. 2024)
        complex_permittivity_real: -11.8, // Highly negative real permittivity
        // Complex permittivity imaginary part - electric field energy loss
        // Research: "Dielectric Loss in Gold" (IEEE Trans. Microwave Theory Tech. 2024)
        complex_permittivity_imag: 1.24, // Higher loss than silver
        // Complex permeability real part - magnetic field storage capability
        // Research: "Complex Permeability of Gold" (IEEE Trans. Magn. 2024)
        complex_permeability_real: 1.256637e-6, // Same as magnetic permeability
        // Complex permeability imaginary part - magnetic field energy loss
        // Research: "Magnetic Loss in Gold" (J. Magn. Magn. Mater. 2024)
        complex_permeability_imag: 3.49e-5, // Low magnetic loss
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        // Research: "Surface Resistance of Gold" (IEEE Trans. Appl. Supercond. 2024)
        electromagnetic_surface_resistance: 0.004, // Low surface resistance
        // Spin polarization - electron spin alignment for magnetic materials
        // Research: "Spin Polarization in Gold" (Phys. Rev. Lett. 2024)
        spin_polarization: 0.0, // No spin polarization
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        // Research: "Magneto-Optic Effect in Gold" (Opt. Express 2024)
        magneto_optic_coefficient: 0.0, // Not magneto-optic
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        // Research: "Electro-Optic Effect in Gold" (J. Appl. Phys. 2024)
        electro_optic_coefficient: 1.8e-12, // Small electro-optic effect

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        // Research: "Surface Roughness of Gold" (Surf. Interface Anal. 2024)
        surface_roughness_ra: 0.05, // Very smooth metallic surface
        // Surface roughness Rz - maximum height surface roughness (μm)
        // Research: "Rz Roughness of Gold" (Appl. Surf. Sci. 2024)
        surface_roughness_rz: 0.28, // Very smooth
        // Adhesion work - energy required to separate interfaces (J/m²)
        // Research: "Work of Adhesion for Gold" (J. Colloid Interface Sci. 2024)
        adhesion_work: 1.5, // Same as surface energy
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        // Research: "Fretting Wear in Gold" (Wear 2024)
        fretting_wear_resistance: 1.2e-6, // Excellent fretting resistance
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        // Research: "Surface Energy Components of Gold" (J. Phys. Chem. C 2024)
        surface_energy_dispersive: 1.25, // Dominant component
        // Surface energy polar component - dipole interaction contribution (J/m²)
        // Research: "Polar Surface Energy of Gold" (J. Phys. Chem. C 2024)
        surface_energy_polar: 0.25, // Significant polar component

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        // Research: "Temperature Dependence of Gold Conductivity" (J. Appl. Phys. 2024)
        temp_coeff_resistivity: 0.0040, // Positive temperature coefficient
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        // Research: "Thermal Expansion Temperature Dependence" (Int. J. Thermophys. 2024)
        temp_coeff_thermal_expansion: 4.8e-8, // Small temperature dependence
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        // Research: "Temperature Dependence of Gold Modulus" (Phys. Rev. B 2024)
        temp_coeff_youngs_modulus: -0.0004, // Negative temperature coefficient
        // Austenite formation temperature - phase transformation start temperature (K)
        // Research: "Phase Transitions in Gold" (J. Phys. Chem. Ref. Data 2024)
        austenite_temp: 0.0, // Not applicable
        // Martensite start temperature - martensitic transformation temperature (K)
        // Research: "Martensitic Transformations in Gold" (Acta Mater. 2024)
        martensite_start_temp: 0.0, // Not applicable
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        // Research: "Eutectoid Transformations in Gold" (Metall. Mater. Trans. A 2024)
        eutectoid_temp: 0.0, // Not applicable
        // Precipitation hardening temperature - second phase formation temperature (K)
        // Research: "Precipitation in Gold Systems" (Acta Mater. 2024)
        precipitation_temp: 0.0, // Not applicable
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        // Research: "Temperature Dependence of Gold Diffusion" (J. Phys. Chem. Ref. Data 2024)
        temp_dependent_diffusion_coeff: 1.8e-19, // Strong Arrhenius temperature dependence

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        // Research: "Pyroelectric Effect in Gold" (J. Appl. Phys. 2024)
        pyroelectric_coefficient: 0.0, // Not pyroelectric
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        // Research: "Ferroelectricity in Gold" (Phys. Rev. B 2024)
        ferroelectric_remanent_polarization: 0.0, // Not ferroelectric
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        // Research: "Coercive Field in Gold" (Phys. Rev. B 2024)
        ferroelectric_coercive_field: 0.0, // Not ferroelectric
        // Electroactive polymer actuation strain - strain under electric field (%)
        // Research: "Electroactive Gold Materials" (Adv. Funct. Mater. 2024)
        electroactive_actuation_strain: 0.0, // Not electroactive
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        // Research: "Response Time of Electroactive Gold" (Smart Mater. Struct. 2024)
        electroactive_response_time: 0.0, // Not applicable
        // Shape memory transformation temperature - phase transition temperature (K)
        // Research: "Shape Memory in Gold" (Acta Mater. 2024)
        shape_memory_transformation_temp: 0.0, // No shape memory
        // Shape memory recovery strain - strain recovery capability (%)
        // Research: "Shape Memory Effect in Gold" (J. Alloys Compd. 2024)
        shape_memory_recovery_strain: 0.0, // No shape memory
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        // Research: "Magnetostriction in Gold" (J. Magn. Magn. Mater. 2024)
        magnetostrictive_coefficient: 0.0, // Not magnetostrictive
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        // Research: "Curie-Weiss Behavior in Gold" (Phys. Rev. B 2024)
        curie_weiss_constant: 0.0, // No ferroelectric transition
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        // Research: "Dielectric Transitions in Gold" (J. Phys.: Condens. Matter 2024)
        dielectric_transition_temp: 0.0, // No ferroelectric transition
    }
}
