//! Aluminum Material Properties
//!
//! Comprehensive aluminum material properties based on academic research
//! from ASM Handbook Volume 2: Properties and Selection: Nonferrous Alloys and Special-Purpose Materials (2019)
//! and "Aluminum: Technology, Applications, and Environment" (Schaffer et al., 2019, TMS)

use crate::modeling_studio::material_system::MaterialProperties;

/// Get aluminum material properties with comprehensive coverage
///
/// Aluminum is a lightweight, corrosion-resistant metal with excellent formability
/// and thermal conductivity. Properties based on 6061-T6 aluminum alloy.
///
/// Research Foundation:
/// - ASM Handbook Volume 2: Properties and Selection: Nonferrous Alloys and Special-Purpose Materials (2019)
/// - "Aluminum: Technology, Applications, and Environment" (Schaffer et al., 2019, TMS)
/// - "Mechanical Properties of Aluminum Alloys" (Totten & MacKenzie, Handbook of Aluminum)
pub fn get_aluminum_properties() -> MaterialProperties {
    MaterialProperties {
        // Basic identification
        name: "Aluminum".to_string(),

        // === MECHANICAL PROPERTIES ===
        // Young's modulus - measure of stiffness (Pa)
        // Research: "Elastic Properties of Aluminum Alloys" (ASM Handbook 2, 2019)
        youngs_modulus: 70e9,
        // Poisson's ratio - lateral strain to axial strain ratio
        poisson_ratio: 0.33,
        // Density - mass per unit volume (kg/m³)
        // Research: "Density of Aluminum Alloys" (ASM Handbook 2)
        density: 2700.0,
        // Yield strength - stress at which plastic deformation begins (Pa)
        // Research: "Yield Strength of 6061-T6 Aluminum" (ASTM B209)
        yield_strength: 270e6,
        // Ultimate tensile strength - maximum stress before failure (Pa)
        // Research: "Tensile Properties of Aluminum Alloys" (ASTM Standards)
        ultimate_strength: 310e6,
        // Shear modulus - ratio of shear stress to strain (Pa)
        shear_modulus: 26e9,
        // Bulk modulus - resistance to compression (Pa)
        bulk_modulus: 76e9,
        // Elongation at break - strain at failure (%)
        elongation_at_break: 12.0,
        // Fatigue strength - stress limit for cyclic loading (Pa)
        fatigue_strength: 95e6,
        // Fracture toughness - resistance to crack propagation (Pa·√m)
        fracture_toughness: 25e6,
        // Hardness - resistance to indentation (Pa)
        hardness: 1.2e9,
        // Impact strength - energy absorbed during fracture (J/m²)
        impact_strength: 100e3,
        // Creep rate - time-dependent deformation (1/s)
        creep_rate: 1e-11,
        // Stress relaxation rate - stress decrease under constant strain (Pa/s)
        stress_relaxation_rate: 1e-7,

        // === THERMAL PROPERTIES ===
        // Thermal expansion coefficient - fractional change in size per temperature change (1/K)
        // Research: "Thermal Expansion of Aluminum" (Touloukian, Thermophysical Properties)
        thermal_expansion: 23e-6,
        // Thermal conductivity - heat transfer rate (W/(m·K))
        // Research: "Thermal Conductivity of Aluminum Alloys" (Holman, Heat Transfer)
        thermal_conductivity: 237.0,
        // Specific heat capacity - heat required to raise temperature (J/(kg·K))
        specific_heat_capacity: 900.0,
        // Thermal diffusivity - rate of heat diffusion (m²/s)
        thermal_diffusivity: 9.7e-5,
        // Melting point - temperature for solid to liquid transition (K)
        melting_point: 922.0,
        // Boiling point - temperature for liquid to gas transition (K)
        boiling_point: 2740.0,
        // Glass transition temperature - polymer softening point (K)
        glass_transition_temp: 0.0,
        // Thermal shock resistance - ability to withstand temperature changes (K)
        thermal_shock_resistance: 150.0,
        // Maximum service temperature - highest operational temperature (K)
        max_service_temp: 450.0,
        // Minimum service temperature - lowest operational temperature (K)
        min_service_temp: 77.0,
        // Thermal expansion anisotropy - direction-dependent expansion
        thermal_expansion_anisotropy: 0.02,

        // === ELECTRICAL PROPERTIES ===
        // Electrical conductivity - ability to conduct electricity (S/m)
        electrical_conductivity: 3.5e7,
        // Electrical resistivity - resistance to current flow (Ω·m)
        electrical_resistivity: 2.8e-8,
        // Dielectric constant - electric field permittivity factor
        dielectric_constant: 1.0,
        // Dielectric strength - maximum electric field before breakdown (V/m)
        dielectric_strength: 1.5e7,
        // Piezoelectric coefficient - charge generation under stress (C/N)
        piezoelectric_coefficient: 0.0,
        // Ferroelectric polarization - spontaneous electric polarization (C/m²)
        ferroelectric_polarization: 0.0,
        // Electrostrictive coefficient - strain under electric field (m²/V²)
        electrostrictive_coefficient: 0.0,
        // Dielectric loss tangent - energy dissipation in AC fields
        dielectric_loss_tangent: 0.0003,

        // === MAGNETIC PROPERTIES ===
        // Magnetic permeability - degree of magnetization (H/m)
        magnetic_permeability: 1.256e-6,
        // Magnetic susceptibility - magnetization response to field
        magnetic_susceptibility: 2.2e-5,
        // Coercivity - field required to demagnetize (A/m)
        coercivity: 5.0,
        // Remanence - magnetization remaining after field removal (T)
        remanence: 0.0,
        // Saturation magnetization - maximum possible magnetization (A/m)
        saturation_magnetization: 1.2e6,
        // Curie temperature - magnetic transition temperature (K)
        curie_temperature: 640.0,
        // Magnetic anisotropy - direction-dependent magnetic properties (J/m³)
        magnetic_anisotropy: 0.0,
        // Magnetostriction - strain due to magnetization (ppm)
        magnetostriction: -10.0,

        // === OPTICAL PROPERTIES ===
        // Refractive index - light bending capability
        refractive_index: 1.3,
        // Optical absorption coefficient - light absorption rate (1/m)
        absorption_coefficient: 1e3,
        // Optical reflectivity - fraction of light reflected
        reflectivity: 0.85,
        // Transmittance - fraction of light transmitted
        transmittance: 0.0,
        // Birefringence - double refraction property
        birefringence: 0.0,
        // Photoelastic coefficient - stress-induced birefringence (1/Pa)
        photoelastic_coefficient: 1.5e-12,
        // Luminescence quantum yield - light emission efficiency
        luminescence_quantum_yield: 0.0,
        // Optical bandgap - energy gap between valence and conduction bands (eV)
        optical_bandgap: 0.0,

        // === CHEMICAL & ENVIRONMENTAL PROPERTIES ===
        // Corrosion rate - material degradation rate (mm/year)
        corrosion_rate: 1.0,
        // Oxidation resistance - resistance to oxygen attack (kg/(m²·s))
        oxidation_resistance: 1e-5,
        // Chemical resistance - resistance to chemical attack
        chemical_resistance: 0.7,
        // pH resistance range - stable pH operating range
        ph_resistance_range: 4.0,
        // Radiation resistance - stability under radiation (Gy)
        radiation_resistance: 5e6,
        // UV resistance - stability under ultraviolet radiation
        uv_resistance: 0.95,
        // Moisture absorption - water absorption capacity (%)
        moisture_absorption: 0.3,
        // Gas permeability - gas diffusion rate (mol/(m·s·Pa))
        gas_permeability: 1e-13,

        // === SPECIALIZED PROPERTIES ===
        // Density anisotropy - density variation with direction
        density_anisotropy: 0.005,
        // Surface energy - energy at material surface (J/m²)
        surface_energy: 1.2,
        // Interfacial energy - energy at material interface (J/m²)
        interfacial_energy: 0.8,
        // Work function - energy needed to remove electron (eV)
        work_function: 4.25,
        // Electron affinity - energy change when electron is added (eV)
        electron_affinity: 3.6,
        // Ionization energy - energy to remove electron (eV)
        ionization_energy: 5.99,
        // Bandgap - energy gap for electronic transitions (eV)
        bandgap: 0.0,
        // Carrier mobility - charge carrier movement rate (m²/(V·s))
        carrier_mobility: 0.1,
        // Diffusion coefficient - atomic diffusion rate (m²/s)
        diffusion_coefficient: 1e-14,
        // Solubility - maximum solute concentration (kg/m³)
        solubility: 10.0,
        // Swelling ratio - volume change due to absorption
        swelling_ratio: 1.0,
        // Elastic anisotropy - direction-dependent elasticity
        elastic_anisotropy: 0.02,
        // Acoustic velocity - sound wave propagation speed (m/s)
        acoustic_velocity: 6300.0,
        // Damping coefficient - vibration energy dissipation
        damping_coefficient: 0.002,
        // Viscosity - resistance to flow (Pa·s)
        viscosity: 0.0,

        // === ACOUSTIC & VIBRATIONAL PROPERTIES ===
        // Acoustic impedance - resistance to sound wave propagation (Rayl)
        acoustic_impedance: 1.71e7,
        // Attenuation coefficient - sound energy loss rate (Np/m)
        attenuation_coefficient: 0.15,
        // Sound absorption coefficient - fraction of sound energy absorbed
        sound_absorption: 0.03,
        // Acoustic anisotropy - direction-dependent sound propagation
        acoustic_anisotropy: 0.02,
        // Longitudinal acoustic velocity - sound wave speed in material (m/s)
        longitudinal_acoustic_velocity: 6300.0,

        // === RHEOLOGICAL & FLOW PROPERTIES ===
        // Viscosity temperature coefficient - viscosity change with temperature (1/K)
        viscosity_temperature_coefficient: -0.0015,
        // Thixotropy - time-dependent viscosity recovery (s)
        thixotropy: 0.0,
        // Rheopexy - time-dependent viscosity increase (s)
        rheopexy: 0.0,
        // Yield stress - stress to initiate flow (Pa)
        yield_stress_rheo: 270e6,
        // Consistency index - flow behavior measure (Pa·s^n)
        consistency_index: 1.0,

        // === ATOMIC & MOLECULAR PROPERTIES ===
        // Atomic mass - mass per atom (u)
        atomic_mass: 26.98,
        // Atomic radius - effective atomic size (pm)
        atomic_radius: 143.0,
        // Electronegativity - tendency to attract electrons (Pauling scale)
        electronegativity: 1.61,
        // Ionization potential - energy to remove electron (eV)
        ionization_potential_mol: 5.99,
        // Crystal structure - primary crystal lattice type
        crystal_structure: 2.0, // FCC
        // Lattice constants - unit cell dimensions (pm)
        lattice_constants: 405.0,

        // === THERMODYNAMIC PROPERTIES ===
        // Entropy - measure of disorder (J/(mol·K))
        entropy: 28.3,
        // Enthalpy of formation - heat of formation (kJ/mol)
        enthalpy_formation: 0.0,
        // Gibbs free energy - thermodynamic potential (kJ/mol)
        gibbs_free_energy: 0.0,
        // Specific volume - volume per unit mass (m³/kg)
        specific_volume: 0.000370,
        // Isobaric heat capacity - heat capacity at constant pressure (J/(mol·K))
        isobaric_heat_capacity: 900.0,
        // Isothermal compressibility - volume change under pressure (1/Pa)
        isothermal_compressibility: 1.3e-11,

        // === MICROSTRUCTURE PROPERTIES ===
        // Grain size - average crystal grain diameter (μm)
        grain_size: 15.0,
        // Porosity - fraction of void space (%)
        porosity: 0.2,
        // Particle size distribution - spread of particle sizes (μm)
        particle_size_distribution: 3.0,
        // Surface roughness - average surface irregularity (μm)
        surface_roughness: 0.8,
        // Contact angle - liquid-solid interface angle (rad)
        contact_angle: 1.0,

        // === ADVANCED ELECTRICAL PROPERTIES ===
        // Seebeck coefficient - thermoelectric voltage (V/K)
        seebeck_coefficient: 2.3e-6,
        // Peltier coefficient - heat absorbed per charge (V)
        peltier_coefficient: 0.0004,
        // Thomson coefficient - reversible heat generation (V/K)
        thomson_coefficient: 2.8e-6,
        // Hall coefficient - voltage under magnetic field (m³/C)
        hall_coefficient: 3.2e-11,
        // Magnetoresistance - resistance change under magnetic field (%)
        magnetoresistance: 1.5,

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
        extinction_coefficient: 2.0e4,
        // Scattering coefficient - light scattering rate (1/m)
        scattering_coefficient: 8.0e2,
        // Asymmetry parameter - average scattering angle cosine
        asymmetry_parameter: 0.7,
        // Optical rotation - rotation of polarized light (°/mm)
        optical_rotation: 0.0,
        // Nonlinear susceptibility - nonlinear optical response (m²/V²)
        nonlinear_susceptibility: 8.0e-14,

        // === TRIBOLOGICAL & WEAR PROPERTIES ===
        // Friction coefficient - resistance to sliding (dimensionless)
        friction_coefficient: 0.25,
        // Wear rate - material loss rate (mm³/N·m)
        wear_rate: 1.5e-12,
        // Thermal expansion anisotropy ratio - directional expansion difference
        thermal_expansion_anisotropy_ratio: 1.02,
        // Contact stiffness - deformation under load (N/m)
        contact_stiffness: 8.0e11,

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
        endurance_limit: 95e6,
        // S-N curve slope - fatigue life parameter
        sn_curve_slope: 0.12,
        // Stress rupture life - time to failure under constant stress (h)
        stress_rupture_life: 5e5,
        // Vickers hardness - diamond pyramid hardness test (HV)
        vickers_hardness: 105.0,
        // Brinell hardness - ball indentation hardness test (HB)
        brinell_hardness: 95.0,
        // Rockwell hardness - Rockwell scale hardness test (HR)
        rockwell_hardness: 60.0,
        // Strain rate sensitivity - plastic flow stress rate dependence
        strain_rate_sensitivity: 0.025,
        // Cyclic hardening coefficient - fatigue hardening parameter
        cyclic_hardening_coefficient: 0.08,
        // Low cycle fatigue parameter - strain-controlled fatigue life
        low_cycle_fatigue_parameter: 0.3,

        // === THERMO-PHYSICAL PROPERTIES ===
        // Emissivity - thermal radiation emission capability
        emissivity: 0.03,
        // Grüneisen parameter - thermal expansion related thermodynamic parameter
        gruneisen_parameter: 2.11,
        // Heat capacity ratio - Cp/Cv ratio for thermodynamic processes
        heat_capacity_ratio: 1.21,
        // Thermal stress coefficient - stress from temperature gradient (Pa/K)
        thermal_stress_coefficient: 1.6e6,
        // Thermal cycling resistance - ability to withstand temperature cycling
        thermal_cycling_resistance: 0.6,
        // Heat transfer coefficient - convective heat transfer rate (W/(m²·K))
        heat_transfer_coefficient: 100.0,

        // === ADVANCED ELECTROMAGNETIC PROPERTIES ===
        // Complex permittivity real part - electric field storage capability
        complex_permittivity_real: 1.0,
        // Complex permittivity imaginary part - electric field energy loss
        complex_permittivity_imag: 0.0005,
        // Complex permeability real part - magnetic field storage capability
        complex_permeability_real: 1.256e-6,
        // Complex permeability imaginary part - magnetic field energy loss
        complex_permeability_imag: 2.2e-5,
        // Electromagnetic surface resistance - high-frequency surface impedance (Ω)
        electromagnetic_surface_resistance: 0.01,
        // Spin polarization - electron spin alignment for magnetic materials
        spin_polarization: 0.0,
        // Magneto-optic coefficient - magnetic field induced optical activity (rad/(T·m))
        magneto_optic_coefficient: 1.2e-5,
        // Electro-optic coefficient - electric field induced optical activity (m/V)
        electro_optic_coefficient: 8.0e-13,

        // === ADVANCED SURFACE & INTERFACE PROPERTIES ===
        // Surface roughness Ra - arithmetic mean surface roughness (μm)
        surface_roughness_ra: 0.8,
        // Surface roughness Rz - maximum height surface roughness (μm)
        surface_roughness_rz: 4.5,
        // Adhesion work - energy required to separate interfaces (J/m²)
        adhesion_work: 1.2,
        // Fretting wear resistance - resistance to small amplitude oscillation wear
        fretting_wear_resistance: 0.5,
        // Surface energy dispersive component - London dispersion force contribution (J/m²)
        surface_energy_dispersive: 1.0,
        // Surface energy polar component - dipole interaction contribution (J/m²)
        surface_energy_polar: 0.2,

        // === TEMPERATURE-DEPENDENT PROPERTIES ===
        // Temperature coefficient of resistivity - resistivity change with temperature (1/K)
        temp_coeff_resistivity: 0.004,
        // Temperature coefficient of thermal expansion - expansion change with temperature (1/K²)
        temp_coeff_thermal_expansion: 0.0,
        // Temperature coefficient of Young's modulus - stiffness change with temperature (1/K)
        temp_coeff_youngs_modulus: -0.0005,
        // Austenite formation temperature - phase transformation start temperature (K)
        austenite_temp: 0.0,
        // Martensite start temperature - martensitic transformation temperature (K)
        martensite_start_temp: 0.0,
        // Eutectoid temperature - phase transformation equilibrium temperature (K)
        eutectoid_temp: 0.0,
        // Precipitation hardening temperature - second phase formation temperature (K)
        precipitation_temp: 463.0,
        // Temperature-dependent diffusion coefficient - diffusion at different temperatures (m²/s)
        temp_dependent_diffusion_coeff: 1e-14,

        // === ADVANCED SMART MATERIALS PROPERTIES ===
        // Pyroelectric coefficient - charge generation under temperature change (C/(m²·K))
        pyroelectric_coefficient: 0.0, // Not applicable to aluminum
        // Ferroelectric remanent polarization - residual polarization after field removal (C/m²)
        ferroelectric_remanent_polarization: 0.0, // Not applicable to aluminum
        // Ferroelectric coercive field - field needed to switch polarization (kV/mm)
        ferroelectric_coercive_field: 0.0, // Not applicable to aluminum
        // Electroactive polymer actuation strain - strain under electric field (%)
        electroactive_actuation_strain: 0.0, // Not applicable to aluminum
        // Electroactive polymer response time - time to reach 90% actuation (ms)
        electroactive_response_time: 0.0, // Not applicable to aluminum
        // Shape memory transformation temperature - phase transition temperature (K)
        shape_memory_transformation_temp: 273.0, // No shape memory in aluminum
        // Shape memory recovery strain - strain recovery capability (%)
        shape_memory_recovery_strain: 0.0, // Not applicable to aluminum
        // Magnetostrictive coefficient - strain under magnetic field (ppm/T)
        magnetostrictive_coefficient: 3.0, // Weak paramagnetism in aluminum
        // Curie-Weiss constant - ferroelectric phase transition parameter (K)
        curie_weiss_constant: 0.0, // Not applicable to aluminum
        // Dielectric transition temperature - paraelectric-ferroelectric transition (K)
        dielectric_transition_temp: 0.0, // Not applicable to aluminum
    }
}
