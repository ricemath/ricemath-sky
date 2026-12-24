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

   function Trim_Name (S : String) return String is
   begin
      for I in S'Range loop
         if S (I) = ' ' then
            return S (S'First .. I - 1);
         end if;
      end loop;
      return S;
   end Trim_Name;

   --  Numbers with an uncertainty. A1 / tan (bend), bend = h + C1 / (h + C2)
   --  degrees; the derivatives are written from the formula.
   function Run
     (Altitude, Pressure_Hpa, Temperature_C : Measured;
      Plain : Result; A, C1, C2 : Real) return Propagated
   is
      use type U.Note_Kind;
      X     : constant array (1 .. 3) of Real :=
        [Altitude.Value, Pressure_Hpa.Value, Temperature_C.Value];
      Sd    : constant array (1 .. 3) of Real :=
        [Altitude.Std_Dev, Pressure_Hpa.Std_Dev, Temperature_C.Std_Dev];
      Names : constant array (1 .. 3) of String (1 .. 14) :=
        ["altitude      ", "pressure_hpa  ", "temperature_c "];
      Lo    : constant array (1 .. 3) of Real :=
        [Min_Altitude, 0.0, -273.0];
      Hi    : constant array (1 .. 3) of Real :=
        [Half_Pi, Real'Last, Real'Last];
      R     : Propagated (3) :=
        (N => 3, Raw => 0.0, Std_Dev => 0.0, Gradient => [others => 0.0],
         Note => <>);
   begin
      for I in Sd'Range loop
         if not U.Is_Valid_Std (Sd (I)) then
            raise U.Binding_Error with
              "std_dev of " & Names (I) & " must be finite and at least 0";
         end if;
      end loop;
      if not Plain.Ok then
         raise U.Binding_Error with Error_Text (Plain.Fault);
      end if;
      R.Raw := Plain.Value;
      declare
         H     : constant Real := To_Degrees (X (1));
         Bend  : constant Real := To_Radians (H + C1 / (H + C2));
         Raw   : constant Real := A / M.Elementary.Tan (Bend);
         Sin_B : constant Real := M.Elementary.Sin (Bend);
         Draw  : constant Real :=
           -A / (Sin_B * Sin_B) * (1.0 - C1 / ((H + C2) * (H + C2)));
         K     : constant Real := C (Sky.Pi_64 / 180.0) / 60.0;
         P     : constant Real := X (2) / 1_010.0;
         T     : constant Real := 283.0 / (273.0 + X (3));
         Corner : constant Boolean :=
           Sd (1) > 0.0 and then abs Raw <= 2.0 * abs Draw * Sd (1);
         Note  : U.Note;
      begin
         for I in X'Range loop
            if Sd (I) > 0.0
              and then (X (I) - 2.0 * Sd (I) < Lo (I)
                        or else X (I) + 2.0 * Sd (I) > Hi (I))
            then
               Note := U.Make_Note (U.Near_Limit, Trim_Name (Names (I)));
               exit;
            end if;
         end loop;
         if Raw > 0.0 or else Corner then
            if Corner and then Note.Kind = U.None then
               Note := U.Make_Note (U.Near_Limit, "altitude");
            end if;
            R.Gradient :=
              [K * P * T * Draw,
               K * Raw * T / 1_010.0,
               -K * Raw * P * T / (273.0 + X (3))];
         end if;
         R.Note := Note;
      end;
      declare
         V : Real := 0.0;
      begin
         for I in 1 .. 3 loop
            V := V + (R.Gradient (I) * Sd (I)) ** 2;
         end loop;
         R.Std_Dev := M.Elementary.Sqrt (V);
      end;
      return R;
   end Run;

   function Refraction_From_Apparent
     (Altitude, Pressure_Hpa, Temperature_C : Measured) return Propagated is
     (Run (Altitude, Pressure_Hpa, Temperature_C,
           Refraction_From_Apparent
             (Altitude.Value, Pressure_Hpa.Value, Temperature_C.Value),
           1.0, 7.31, 4.4));

   function Refraction_From_True
     (Altitude, Pressure_Hpa, Temperature_C : Measured) return Propagated is
     (Run (Altitude, Pressure_Hpa, Temperature_C,
           Refraction_From_True
             (Altitude.Value, Pressure_Hpa.Value, Temperature_C.Value),
           1.02, 10.3, 5.11));

end Ricemath_Sky.Refraction;
