with Ricemath_Sky.Math;
package body Ricemath_Sky.Refraction
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);

   function C (X : Long_Float) return Real is (Real (X));

   Half_Pi      : constant Real := C (Sky.Pi_64 / 2.0);
   Min_Altitude : constant Real := C (-2.0 * (Sky.Pi_64 / 180.0));

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Fail (Name, Reason : String) return Result is
     (Ok => False, Fault => Invalid (Name, Reason));

   --  Rust to_degrees and to_radians.
   function To_Degrees (X : Real) return Real is
     (X * C (180.0 / Sky.Pi_64));
   function To_Radians (X : Real) return Real is
     (X * C (Sky.Pi_64 / 180.0));

   function Scaled_Radians
     (Raw_Arcmin, Pressure_Hpa, Temperature_C : Real) return Real
   is
      Arcmin : constant Real :=
        Real'Max (Raw_Arcmin, 0.0) * (Pressure_Hpa / 1_010.0)
        * (283.0 / (273.0 + Temperature_C)) / 60.0;
   begin
      return To_Radians (Arcmin);
   end Scaled_Radians;

   --  An error result, or a value result with 0 when the inputs are good.
   function Check_Inputs
     (Altitude, Pressure_Hpa, Temperature_C : Real) return Result
   is
   begin
      if not (Is_Finite (Altitude) and then Altitude >= Min_Altitude
              and then Altitude <= Half_Pi)
      then
         return Fail
           ("altitude", "must be finite and in [-2 degrees, pi/2]");
      elsif not (Is_Finite (Pressure_Hpa) and then Pressure_Hpa >= 0.0) then
         return Fail ("pressure_hpa", "must be finite and at least 0");
      elsif not (Is_Finite (Temperature_C)
                 and then Temperature_C > -273.0)
      then
         return Fail ("temperature_c", "must be finite and above -273");
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Inputs;

   function Refraction_From_Apparent
     (Altitude, Pressure_Hpa, Temperature_C : Real) return Result
   is
      Check : constant Result :=
        Check_Inputs (Altitude, Pressure_Hpa, Temperature_C);
   begin
      if not Check.Ok then
         return Check;
      end if;
      declare
         H    : constant Real := To_Degrees (Altitude);
         Bend : constant Real := H + C (7.31) / (H + C (4.4));
         Raw  : constant Real := 1.0 / M.Elementary.Tan (To_Radians (Bend));
      begin
         return (Ok    => True,
                 Value => Scaled_Radians (Raw, Pressure_Hpa, Temperature_C));
      end;
   end Refraction_From_Apparent;

   function Refraction_From_True
     (Altitude, Pressure_Hpa, Temperature_C : Real) return Result
   is
      Check : constant Result :=
        Check_Inputs (Altitude, Pressure_Hpa, Temperature_C);
   begin
      if not Check.Ok then
         return Check;
      end if;
      declare
         H    : constant Real := To_Degrees (Altitude);
         Bend : constant Real := H + C (10.3) / (H + C (5.11));
         Raw  : constant Real :=
           C (1.02) / M.Elementary.Tan (To_Radians (Bend));
      begin
         return (Ok    => True,
                 Value => Scaled_Radians (Raw, Pressure_Hpa, Temperature_C));
      end;
   end Refraction_From_True;

end Ricemath_Sky.Refraction;
