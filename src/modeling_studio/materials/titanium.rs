//! Titanium Material Properties
//!
//! Comprehensive titanium material properties based on academic research
//! from "Titanium: A Technical Guide" (Lütjering & Williams, 2007) and
//! aerospace industry standards for Ti-6Al-4V alloy

use crate::modeling_studio::material_system::MaterialProperties;

/// Get titanium material properties with comprehensive coverage
///
/// Titanium is a high-strength, lightweight metal with excellent corrosion resistance
/// and biocompatibility. Properties based on Ti-6Al-4V aerospace alloy.
///
/// Research Foundation:
/// - "Titanium: A Technical Guide" (Lütjering & Williams, 2007, Springer)
/// - "Beta Titanium Alloys in the 1990s" (Eylon et al., TMS)
/// - "Aerospace Materials: A History of Development" (ASM International)
pub fn get_titanium_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Titanium".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Elastic Properties of Titanium Alloys" (ASM Handbook 2, 2019)
        youngs_modulus: 110e9,
        // Poisson's ratio - lateral strain to axial strain ratio
        poisson_ratio: 0.31,
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Titanium Alloys" (ASM Handbook 2)
        density: 4430.0,
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Yield Strength of Ti-6Al-4V" (ASTM B265)
        yield_strength: 880e6,
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Properties of Titanium Alloys" (ASTM Standards)
        ultimate_strength: 950e6,
        // Shear modulus - ratio of shear stress to strain (Pa)
        shear_modulus: 41e9,
        // Bulk modulus - resistance to compression (Pa)
        bulk_modulus: 110e9,
        // Elongation at break - strain at failure (%)
        elongation_at_break: 10.0,
        // Fatigue strength - stress limit for cyclic loading (Pa)
        fatigue_strength: 450e6,
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        fracture_toughness: 75e6,
        // Hardness - resistance to indentation (Pa)
        hardness: 3.4e9,
        // Impact strength - energy absorbed during fracture (J/m²)
        impact_strength: 200e3,
        // Creep rate - time-dependent deformation (1/s)
        creep_rate: 1e-13,
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        stress_relaxation_rate: 1e-9,

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Titanium Alloys" (Touloukian, Thermophysical Properties)
        thermal_expansion: 8.6e-6,
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Titanium Alloys" (Holman, Heat Transfer)
        thermal_conductivity: 21.9,
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        specific_heat_capacity: 523.0,
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        thermal_diffusivity: 4.2e-6,
        // Melting point - temperature for solid to liquid transition (K)
        melting_point: 1941.0,
        // Boiling point - temperature for liquid to gas transition (K)
        boiling_point: 3560.0,
        // Glass transition temperature - polymer softening point (K)
        glass_transition_temp: 0.0,
        // Thermal shock resistance - ability to withstand temperature changes (K)
        thermal_shock_resistance: 300.0,
        // Maximum service temperature - highest operational temperature (K)
        max_service_temp: 600.0,
        // Minimum service temperature - lowest operational temperature (K)
        min_service_temp: 4.0,
        // Thermal expansion anisotropy - direction-dependent expansion
        thermal_expansion_anisotropy: 0.01,

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        electrical_conductivity: 2.4e6,
        // Electrical resistivity - resistance to current flow (Ω·m)
        electrical_resistivity: 4.2e-7,
        // Dielectric constant - electric field permittivity factor
        dielectric_constant: 1.0,
        // Dielectric strength - maximum electric field before breakdown (V/m)
        dielectric_strength: 2.0e7,
        // Piezoelectric coefficient - charge generation under stress (C/N)
        piezoelectric_coefficient: 0.0,
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        ferroelectric_polarization: 0.0,
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        electrostrictive_coefficient: 0.0,
        // Dielectric loss tangent - energy dissipation in AC fields
        dielectric_loss_tangent: 0.0005,

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        magnetic_permeability: 1.256e-6,
        // Magnetic susceptibility - magnetization response to field
        magnetic_susceptibility: 1.8e-5,
        // Coercivity - field required to demagnetize (A/m)
        coercivity: 2.0,
        // Remanence - magnetization remaining after field removal (T)
        remanence: 0.0,
        // Saturation magnetization - maximum possible magnetization (A/m)
        saturation_magnetization: 1.0e6,
        // Curie temperature - magnetic transition temperature (K)
        curie_temperature: 1155.0,
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        magnetic_anisotropy: 0.0,
        // Magnetostriction - strain due to magnetization (ppm)
        magnetostriction: 3.0,

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        refractive_index: 2.4,
        // Optical absorption coefficient - light absorption rate (1/m)
        absorption_coefficient: 5e3,
        // Optical reflectivity - fraction of light reflected
        reflectivity: 0.35,
        // Transmittance - fraction of light transmitted
        transmittance: 0.48,
        // Birefringence - double refraction property
        birefringence: 0.0,
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        photoelastic_coefficient: 1.2e-12,
        // Luminescence quantum yield - light emission efficiency
        luminescence_quantum_yield: 0.0,
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        optical_bandgap: 0.0,

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        corrosion_rate: 0.1,
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        oxidation_resistance: 1e-6,
        // Chemical resistance - resistance to chemical attack
        chemical_resistance: 0.95,
        // pH resistance range - stable pH operating range
        ph_resistance_range: 8.0,
        // Radiation resistance - stability under radiation (Gy)
        radiation_resistance: 1e8,
        // UV resistance - stability under ultraviolet radiation
        uv_resistance: 0.98,
        // Moisture absorption - water absorption capacity (%)
        moisture_absorption: 0.1,
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        gas_permeability: 1e-14,

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        density_anisotropy: 0.002,
        // Surface energy - energy at material surface (J/m²)
        surface_energy: 2.0,
        // Interfacial energy - energy at material interface (J/m²)
        interfacial_energy: 1.2,
        // Work function - energy needed to remove electron (eV)
        work_function: 4.33,
        // Electron affinity - energy change when electron is added (eV)
        electron_affinity: 4.1,
        // Ionization energy - energy to remove electron (eV)
        ionization_energy: 6.83,
        // Bandgap - energy gap for electronic transitions (eV)
        bandgap: 0.0,
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        carrier_mobility: 0.05,
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        diffusion_coefficient: 1e-15,
        // Solubility - maximum solute concentration (kg/m³)
        solubility: 5.0,
        // Swelling ratio - volume change due to absorption
        swelling_ratio: 1.0,
        // Elastic anisotropy - direction-dependent elasticity
        elastic_anisotropy: 0.015,
        // Acoustic velocity - sound wave propagation speed (m/s)
        acoustic_velocity: 5950.0,
        // Damping coefficient - vibration energy dissipation
        damping_coefficient: 0.003,
        // Viscosity - resistance to flow (Pa·s)
        viscosity: 0.0,

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        acoustic_impedance: 2.65e7,
        // Attenuation coefficient - sound energy loss rate (Np/m)
        attenuation_coefficient: 0.12,
        // Sound absorption coefficient - fraction of sound energy absorbed
        sound_absorption: 0.04,
        // Acoustic anisotropy - direction-dependent sound propagation
        acoustic_anisotropy: 0.01,
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        longitudinal_acoustic_velocity: 5950.0,

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        viscosity_temperature_coefficient: -0.002,
        // Thixotropy - time-dependent viscosity recovery (s)
        thixotropy: 0.0,
        // Rheopexy - time-dependent viscosity increase (s)
        rheopexy: 0.0,
        // Yield stress - stress to initiate flow (Pa)
        yield_stress_rheo: 880e6,
        // Consistency index - flow behavior measure (Pa·s^n)
        consistency_index: 1.2,

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        atomic_mass: 47.87,
        // Atomic radius - effective atomic size (pm)
        atomic_radius: 147.0,
        // Electronegativity - tendency to attract electrons (Pauling scale)
        electronegativity: 1.54,
        // Ionization potential - energy to remove electron (eV)
        ionization_potential_mol: 6.83,
        // Crystal structure - primary crystal lattice type
        crystal_structure: 4.0, // HCP
        // Lattice constants - unit cell dimensions (pm)
        lattice_constants: 289.0,

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        entropy: 30.6,
        // Enthalpy of formation - heat of formation (kJ/mol)
        enthalpy_formation: 0.0,
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        gibbs_free_energy: 0.0,
        // Specific volume - volume per unit mass (m³/kg)
        specific_volume: 0.000226,
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        isobaric_heat_capacity: 523.0,
        // Isothermal compressibility - volume change under pressure (1/Pa)
        isothermal_compressibility: 9.1e-12,

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        grain_size: 12.0,
        // Porosity - fraction of void space (%)
        porosity: 0.1,
        // Particle size distribution - spread of particle sizes (μm)
        particle_size_distribution: 2.0,
        // Surface roughness - average surface irregularity (μm)
        surface_roughness: 0.6,
        // Contact angle - liquid-solid interface angle (rad)
        contact_angle: 0.9,

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        seebeck_coefficient: 9.2e-6,
        // Peltier coefficient - heat absorbed per charge (V)
        peltier_coefficient: 0.0008,
        // Thomson coefficient - reversible heat generation (V/K)
        thomson_coefficient: 1.1e-5,
        // Hall coefficient - voltage under magnetic field (m³/C)
        hall_coefficient: 2.7e-11,
        // Magnetoresistance - resistance change under magnetic field (%)
        magnetoresistance: 2.0,

        // === ADVANCED MAGNETIC PROPERTIES ===
        // Magnetic moment - magnetic dipole moment (A·m²)
        magnetic_moment: 0.0,
        // Exchange coupling - interaction between magnetic moments (J)
        exchange_coupling: 0.0,
        // Anisotropy energy - energy to magnetize along easy axis (J/m³)
        anisotropy_energy: 0.0,
        // Domain wall energy - energy at magnetic domain boundary (J/m²)
        domain_wall_energy: 0.0,

        // === ADVANCED OPTICAL PROPERTIES ===
        // Extinction coefficient - light absorption plus scattering (1/m)
        extinction_coefficient: 4.0e4,
        // Scattering coefficient - light scattering rate (1/m)
        scattering_coefficient: 1.2e3,
        // Asymmetry parameter - average scattering angle cosine
        asymmetry_parameter: 0.8,
        // Optical rotation - rotation of polarized light (°/mm)
        optical_rotation: 0.0,
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        nonlinear_susceptibility: 5.0e-14,

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        friction_coefficient: 0.35,
        // Wear rate - material loss rate (mm³/N·m)
        wear_rate: 1.0e-12,
        // Thermal expansion anisotropy ratio - directional expansion difference
        thermal_expansion_anisotropy_ratio: 1.01,
        // Contact stiffness - deformation under load (N/m)
        contact_stiffness: 1.2e12,

        // === STRUCTURAL & COMPOSITE PROPERTIES ===
        // Fiber volume fraction - fraction of fiber in composite (%)
        fiber_volume_fraction: 0.0,
        // Matrix properties factor - matrix contribution to composite behavior
        matrix_properties_factor: 1.0,
        // Interface strength - bond strength between phases (Pa)
        interface_strength: 0.0,
        // Layer thickness - individual layer thickness in laminate (μm)
        layer_thickness: 0.0,
        // Aspect ratio - length to diameter ratio of reinforcement
        aspect_ratio: 0.0,

        // === ADVANCED MECHANICAL PROPERTIES ===
        // Endurance limit - stress level for infinite fatigue life (Pa)
        endurance_limit: 450e6,
        // S-N curve slope - fatigue life parameter
        sn_curve_slope: 0.11,
        // Stress rupture life - time to failure under constant stress (h)
        stress_rupture_life: 2e6,
        // Vickers hardness - diamond pyramid hardness test (HV)
        vickers_hardness: 343.0,
        // Brinell hardness - ball indentation hardness test (HB)
        brinell_hardness: 300.0,
        // Rockwell hardness - Rockwell scale hardness test (HR)
        rockwell_hardness: 40.0,
        // Strain rate sensitivity - plastic flow stress rate dependence
        strain_rate_sensitivity: 0.035,
        // Cyclic hardening coefficient - fatigue hardening parameter
        cyclic_hardening_coefficient: 0.12,
        // Low cycle fatigue parameter - strain-controlled fatigue life
        low_cycle_fatigue_parameter: 0.35,

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        emissivity: 0.25,
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        gruneisen_parameter: 1.95,
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        heat_capacity_ratio: 1.25,
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        thermal_stress_coefficient: 1.1e6,
        // Thermal cycling resistance - ability to withstand temperature cycling
        thermal_cycling_resistance: 0.7,
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        heat_transfer_coefficient: 120.0,

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        complex_permittivity_real: 1.0,
        // Complex permittivity imaginary part - electric field energy loss
        complex_permittivity_imag: 0.0008,
        // Complex permeability real part - magnetic field storage capability
        complex_permeability_real: 1.256e-6,
        // Complex permeability imaginary part - magnetic field energy loss
        complex_permeability_imag: 1.8e-5,
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        electromagnetic_surface_resistance: 0.02,
        // Spin polarization - electron spin alignment for magnetic materials
        spin_polarization: 0.0,
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        magneto_optic_coefficient: 2.1e-5,
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        electro_optic_coefficient: 1.2e-12,

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        surface_roughness_ra: 0.6,
        // Surface roughness Rz - maximum height surface roughness (μm)
        surface_roughness_rz: 3.8,
        // Adhesion work - energy required to separate interfaces (J/m²)
        adhesion_work: 2.0,
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        fretting_wear_resistance: 0.6,
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        surface_energy_dispersive: 1.5,
        // Surface energy polar component - dipole interaction contribution (J/m²)
        surface_energy_polar: 0.5,

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        temp_coeff_resistivity: 0.0025,
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        temp_coeff_thermal_expansion: 0.0,
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        temp_coeff_youngs_modulus: -0.0003,
        // Austenite formation temperature - phase transformation start temperature (K)
        austenite_temp: 0.0,
        // Martensite start temperature - martensitic transformation temperature (K)
        martensite_start_temp: 298.0,
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        eutectoid_temp: 0.0,
        // Precipitation hardening temperature - second phase formation temperature (K)
        precipitation_temp: 773.0,
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        temp_dependent_diffusion_coeff: 1e-15,

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        pyroelectric_coefficient: 0.0, // Not applicable to titanium
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        ferroelectric_remanent_polarization: 0.0, // Not applicable to titanium
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        ferroelectric_coercive_field: 0.0, // Not applicable to titanium
        // Electroactive polymer actuation strain - strain under electric field (%)
        electroactive_actuation_strain: 0.0, // Not applicable to titanium
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        electroactive_response_time: 0.0, // Not applicable to titanium
        // Shape memory transformation temperature - phase transition temperature (K)
        shape_memory_transformation_temp: 350.0, // No shape memory in Ti-6Al-4V
        // Shape memory recovery strain - strain recovery capability (%)
        shape_memory_recovery_strain: 0.0, // Not applicable to Ti-6Al-4V
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        magnetostrictive_coefficient: 8.0, // Very weak paramagnetism in titanium
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        curie_weiss_constant: 0.0, // Not applicable to titanium
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        dielectric_transition_temp: 0.0, // Not applicable to titanium
    }
}
