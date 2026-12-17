--  Illumination: the phase angle, the illuminated fraction and the position
--  angle of the bright limb of the Moon. Angles are in radians. Same checks
--  and same order as src/illumination.rs.
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Illumination
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  A value or an error.
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Phase angle at the Moon, radians in [0, pi]:
   --  i = atan2 (R sin psi, Delta - R cos psi). Inputs: elongation psi in
   --  radians, sun_distance_km R and moon_distance_km Delta in km. Errors in
   --  this order: elongation (finite, in [0, pi]), sun_distance_km,
   --  moon_distance_km (finite, above 0).
   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Real) return Result;

   --  Illuminated fraction k = cos (i / 2) ** 2, from 0 to 1. Input: phase
   --  angle i in radians. Error: phase_angle (not finite or not in [0, pi]).
   function Illuminated_Fraction (Phase_Angle : Real) return Result;

   --  Position angle of the bright limb, radians in [0, 2 pi), north towards
   --  east: chi = atan2 (cos d0 sin (a0 - a),
   --  sin d0 cos d - cos d0 sin d cos (a0 - a)). Inputs in radians. Errors in
   --  argument order: sun_right_ascension, sun_declination,
   --  moon_right_ascension, moon_declination.
   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Real) return Result;

end Ricemath_Sky.Illumination;
