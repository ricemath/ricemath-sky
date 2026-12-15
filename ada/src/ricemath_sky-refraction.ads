--  Refraction: atmospheric refraction in radians. Same checks and same order
--  as src/refraction.rs.
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Refraction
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

   --  Bennett: R = cot (h + 7.31 / (h + 4.4)) in arcminutes, h in degrees,
   --  times (P / 1010) (283 / (273 + T)), clipped at 0, in radians. Inputs:
   --  apparent altitude in radians, pressure_hpa in hPa, temperature_c in
   --  degrees C. Errors in this order: altitude (finite, in
   --  [-2 degrees, pi/2]), pressure_hpa (finite, at least 0),
   --  temperature_c (finite, above -273).
   function Refraction_From_Apparent
     (Altitude, Pressure_Hpa, Temperature_C : Real) return Result;

   --  Saemundsson: R = 1.02 cot (h + 10.3 / (h + 5.11)), h the true
   --  altitude. Same units and errors as Refraction_From_Apparent.
   function Refraction_From_True
     (Altitude, Pressure_Hpa, Temperature_C : Real) return Result;

end Ricemath_Sky.Refraction;
