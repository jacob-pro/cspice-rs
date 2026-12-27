//! Coordinate components for Geometry Finder searches.
use super::{Cylindrical, Geodetic, Latitudinal, Planetographic, RaDec, Rectangular, Spherical};
use std::ffi::CStr;

/// A coordinate system and one of its scalar components for a Geometry Finder search.
///
/// Use the associated constants on the position types, such as [`RaDec::DEC`]
/// for declination or [`Geodetic::ALTITUDE`] for geodetic altitude.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CoordinateComponent {
    pub(crate) system: &'static CStr,
    pub(crate) component: &'static CStr,
}

macro_rules! coordinate_components {
    ($position:ident, $system:literal, $($name:ident => $component:literal),+ $(,)?) => {
        impl $position {
            pub(crate) const SYSTEM: &'static CStr = $system;

            $(
                pub const $name: CoordinateComponent = CoordinateComponent {
                    system: Self::SYSTEM,
                    component: $component,
                };
            )+
        }
    };
}

coordinate_components!(Rectangular, c"RECTANGULAR",
    X => c"X",
    Y => c"Y",
    Z => c"Z",
);
coordinate_components!(Latitudinal, c"LATITUDINAL",
    RADIUS => c"RADIUS",
    LONGITUDE => c"LONGITUDE",
    LATITUDE => c"LATITUDE",
);
coordinate_components!(RaDec, c"RA/DEC",
    RANGE => c"RANGE",
    RA => c"RIGHT ASCENSION",
    DEC => c"DECLINATION",
);
coordinate_components!(Spherical, c"SPHERICAL",
    RADIUS => c"RADIUS",
    COLATITUDE => c"COLATITUDE",
    LONGITUDE => c"LONGITUDE",
);
coordinate_components!(Cylindrical, c"CYLINDRICAL",
    RADIUS => c"RADIUS",
    LONGITUDE => c"LONGITUDE",
    Z => c"Z",
);
coordinate_components!(Geodetic, c"GEODETIC",
    LONGITUDE => c"LONGITUDE",
    LATITUDE => c"LATITUDE",
    ALTITUDE => c"ALTITUDE",
);
coordinate_components!(Planetographic, c"PLANETOGRAPHIC",
    LONGITUDE => c"LONGITUDE",
    LATITUDE => c"LATITUDE",
    ALTITUDE => c"ALTITUDE",
);
