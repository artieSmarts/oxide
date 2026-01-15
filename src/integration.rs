pub enum IntegrationMethod {
    RungeKutta4,
    Verlet,
    Euler,
}

impl Default for IntegrationMethod {
    fn default() -> Self {
        Self::RungeKutta4
    }
}
