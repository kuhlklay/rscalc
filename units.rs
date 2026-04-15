use std::collections::HashMap;
use rust_decimal::prelude::*;
use std::sync::Arc;
use std::fmt::{Debug, Formatter, Result};

pub struct Unit {
    pub name: String,
    pub dimension: String,
    pub to_std: Arc<dyn Fn(Decimal) -> Decimal + Send + Sync>,
    pub from_std: Arc<dyn Fn(Decimal) -> Decimal + Send + Sync>,
}

impl Unit {
    pub fn independent(
        name: &str,
        dim: &str,
        to_std: fn(Decimal) -> Decimal,
        from_std: fn(Decimal) -> Decimal,
    ) -> Self {
        Self {
            name: name.into(),
            dimension: dim.into(),
            to_std: Arc::new(to_std),
            from_std: Arc::new(from_std),
        }
    }

    pub fn divide_from_std(name: &str, dim: &str, factor: Decimal) -> Self {
        Self {
            name: name.into(),
            dimension: dim.into(),
            to_std: Arc::new(move |v| v * factor),
            from_std: Arc::new(move |v| v / factor),
        }
    }

    pub fn multiply_from_std(name: &str, dim: &str, factor: Decimal) -> Self {
        Self {
            name: name.into(),
            dimension: dim.into(),
            to_std: Arc::new(move |v| v / factor),
            from_std: Arc::new(move |v| v * factor),
        }
    }

    pub fn standard(name: &str, dim: &str) -> Self {
        Self {
            name: name.into(),
            dimension: dim.into(),
            to_std: Arc::new(|v| v),
            from_std: Arc::new(|v| v),
        }
    }

    pub fn dimensionless() -> Self {
        Self::standard("", "none")
    }

    pub fn is_dimensionless(&self) -> bool {
        self.dimension == "none"
    }

    pub fn is_compatible(&self, other: &Unit) -> bool {
        self.dimension == other.dimension
    }
}

// Clone geht automatisch mit Arc
impl Clone for Unit {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            dimension: self.dimension.clone(),
            to_std: self.to_std.clone(),
            from_std: self.from_std.clone(),
        }
    }
}

// Debug manuell: nur Name + Dimension
impl Debug for Unit {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Unit")
            .field("name", &self.name)
            .field("dimension", &self.dimension)
            .finish()
    }
}

impl PartialEq for Unit {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.dimension == other.dimension
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quantity {
    pub value: Decimal,
    pub unit: Unit,
}

impl Quantity {
    pub fn new(value: Decimal, unit: Unit) -> Self {
        Self { value, unit }
    }
}

pub fn unit_definitions() -> HashMap<String, Unit> {
    let mut units = HashMap::new();
    
    // --- Länge: Standard = m ---
    units.insert("m".into(), Unit::standard("m", "length"));
    units.insert("cm".into(), Unit::divide_from_std("cm", "length", Decimal::new(1, 2))); // 0.01 m
    units.insert("mm".into(), Unit::divide_from_std("mm", "length", Decimal::new(1, 3))); // 0.001 m
    units.insert("km".into(), Unit::divide_from_std("km", "length", Decimal::new(1000, 0))); // 1000 m
    units.insert("in".into(), Unit::divide_from_std("in", "length", Decimal::new(254, 4))); // 0.0254 m
    units.insert("ft".into(), Unit::divide_from_std("ft", "length", Decimal::new(3048, 4))); // 0.3048 m
    units.insert("yd".into(), Unit::divide_from_std("yd", "length", Decimal::new(9144, 4))); // 0.9144 m
    units.insert("mi".into(), Unit::divide_from_std("mi", "length", Decimal::new(160934, 2))); // 1609.34 m

    // --- Fläche: Standard = m^2 ---
    units.insert("m2".into(), Unit::standard("m2", "area"));
    units.insert("cm2".into(), Unit::divide_from_std("cm2", "area", Decimal::new(1, 4))); // 0.0001 m2
    units.insert("mm2".into(), Unit::divide_from_std("mm2", "area", Decimal::new(1, 6))); // 1e-6 m2
    units.insert("km2".into(), Unit::divide_from_std("km2", "area", Decimal::new(1_000_000, 0))); // 1e6 m2

    // --- Volumen: Standard = l ---
    units.insert("l".into(), Unit::standard("l", "volume"));
    units.insert("ml".into(), Unit::divide_from_std("ml", "volume", Decimal::new(1, 3))); // 0.001 l
    units.insert("dl".into(), Unit::divide_from_std("dl", "volume", Decimal::new(1, 1))); // 0.1 l
    units.insert("m3".into(), Unit::divide_from_std("m3", "volume", Decimal::new(1000, 0))); // 1000 l

    // --- Masse: Standard = kg ---
    units.insert("kg".into(), Unit::standard("kg", "mass"));
    units.insert("g".into(), Unit::divide_from_std("g", "mass", Decimal::new(1, 3))); // 0.001 kg
    units.insert("mg".into(), Unit::divide_from_std("mg", "mass", Decimal::new(1, 6))); // 1e-6 kg
    units.insert("t".into(), Unit::divide_from_std("t", "mass", Decimal::new(1000, 0))); // 1000 kg
    units.insert("lb".into(), Unit::divide_from_std("lb", "mass", Decimal::new(45359237, 8))); // 0.45359237 kg

    // --- Dichte: Standard = kg/m^3 ---
    units.insert("kg/m3".into(), Unit::standard("kg/m3", "density"));
    units.insert("g/cm3".into(), Unit::divide_from_std("g/cm3", "density", Decimal::new(1000, 0))); // 1000 kg/m3

    // --- Winkel: Standard = deg ---
    units.insert("deg".into(), Unit::standard("deg", "angle"));
    units.insert("rad".into(), Unit::divide_from_std("rad", "angle", Decimal::new(57295779, 7))); // ~57.2957795 deg

    // --- Zeit: Standard = s ---
    units.insert("s".into(), Unit::standard("s", "time"));
    units.insert("ms".into(), Unit::divide_from_std("ms", "time", Decimal::new(1, 3)));
    units.insert("min".into(), Unit::divide_from_std("min", "time", Decimal::new(60, 0)));
    units.insert("h".into(), Unit::divide_from_std("h", "time", Decimal::new(3600, 0)));

    // --- Energie: Standard = J ---
    units.insert("J".into(), Unit::standard("J", "energy"));
    units.insert("kJ".into(), Unit::divide_from_std("kJ", "energy", Decimal::new(1000, 0)));
    units.insert("cal".into(), Unit::divide_from_std("cal", "energy", Decimal::new(4184, 0))); // kleine Kalorie

    // --- Leistung: Standard = W ---
    units.insert("W".into(), Unit::standard("W", "power"));
    units.insert("kW".into(), Unit::divide_from_std("kW", "power", Decimal::new(1000, 0)));

    // --- Druck: Standard = Pa ---
    units.insert("Pa".into(), Unit::standard("Pa", "pressure"));
    units.insert("kPa".into(), Unit::divide_from_std("kPa", "pressure", Decimal::new(1000, 0)));
    units.insert("bar".into(), Unit::divide_from_std("bar", "pressure", Decimal::new(100000, 0)));

    // --- Temperatur: Standard = K ---
    units.insert("K".into(), Unit::standard("K", "temperature"));
    units.insert("°C".into(), Unit::independent("°C", "temperature", 
        |v| v + Decimal::new(27315, 2),
        |v| v - Decimal::new(27315, 2)
    ));
    units.insert("°F".into(), Unit::independent("°F", "temperature",
        |v| (v - Decimal::new(32, 0)) * Decimal::new(5, 0) / Decimal::new(9, 0) + Decimal::new(27315, 2),
        |v| (v - Decimal::new(27315, 2)) * Decimal::new(9, 0) / Decimal::new(5, 0) + Decimal::new(32, 0),
    ));

    // --- Geschwindigkeit: Standard = m/s ---
    units.insert("m/s".into(), Unit::standard("m/s", "speed"));
    units.insert("km/h".into(), Unit::divide_from_std("km/h", "speed", Decimal::new(36, 1)));

    // --- Währung: Standard = USD ---
    units.insert("USD".into(), Unit::standard("USD", "currency"));
    units.insert("EUR".into(), Unit::multiply_from_std("EUR", "currency", Decimal::new(117, 2)));
    units.insert("GBP".into(), Unit::multiply_from_std("GBP", "currency", Decimal::new(74, 2)));
    units.insert("JPY".into(), Unit::multiply_from_std("JPY", "currency", Decimal::new(14717, 2)));
    units.insert("CHF".into(), Unit::multiply_from_std("CHF", "currency", Decimal::new(93, 2)));
    units.insert("CNY".into(), Unit::multiply_from_std("CNY", "currency", Decimal::new(710, 2)));
    units.insert("INR".into(), Unit::multiply_from_std("INR", "currency", Decimal::new(82, 2)));
    units.insert("RUB".into(), Unit::multiply_from_std("RUB", "currency", Decimal::new(63, 2)));

    units
}