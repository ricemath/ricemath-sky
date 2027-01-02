with Ada.Strings.Fixed;
with Ricemath_Sky.Math;
package body Ricemath_Sky.Illumination
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);

   function C (X : Long_Float) return Real is (Real (X));

   Pi      : constant Real := C (Sky.Pi_64);
   Half_Pi : constant Real := C (Sky.Pi_64 / 2.0);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Fail (Name, Reason : String) return Result is
     (Ok => False, Fault => Invalid (Name, Reason));

   function Zero_Pi_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V >= 0.0 and then V <= Pi));

   function Distance_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V > 0.0));

   function Latitude_Bad (V : Real) return Boolean is
     (not (Is_Finite (V) and then V >= -Half_Pi and then V <= Half_Pi));

   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Real) return Result
   is
   begin
      if Zero_Pi_Bad (Elongation) then
         return Fail ("elongation", "must be finite and in [0, pi]");
      elsif Distance_Bad (Sun_Distance_Km) then
         return Fail ("sun_distance_km", "must be finite and greater than 0");
      elsif Distance_Bad (Moon_Distance_Km) then
         return Fail
           ("moon_distance_km", "must be finite and greater than 0");
      end if;
      declare
         S      : constant Real := M.Elementary.Sin (Elongation);
         Cs     : constant Real := M.Elementary.Cos (Elongation);
         Scale  : constant Real :=
           (if Sun_Distance_Km > Moon_Distance_Km then Sun_Distance_Km
            else Moon_Distance_Km);
         Scaled : constant Boolean :=
           Scale > C (1.0E100) or else Scale < C (1.0E-100);
         Sun    : constant Real :=
           (if Scaled then Sun_Distance_Km / Scale else Sun_Distance_Km);
         Moon   : constant Real :=
           (if Scaled then Moon_Distance_Km / Scale else Moon_Distance_Km);
      begin
         return (Ok => True, Value => M.Atan2 (Sun * S, Moon - Sun * Cs));
      end;
   end Phase_Angle;

   --  The arithmetic of Illuminated_Fraction, for the plain and batch call.
   function Fraction_Value (Phase_Angle : Real) return Real is
      Half : constant Real := M.Elementary.Cos (Phase_Angle / 2.0);
   begin
      return Half * Half;
   end Fraction_Value;

   function Illuminated_Fraction (Phase_Angle : Real) return Result is
   begin
      if Zero_Pi_Bad (Phase_Angle) then
         return Fail ("phase_angle", "must be finite and in [0, pi]");
      end if;
      return (Ok => True, Value => Fraction_Value (Phase_Angle));
   end Illuminated_Fraction;

   procedure Illuminated_Fraction_Batch
     (Phase_Angle : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   is
      Out_Off : constant Natural := Output'First;
   begin
      Bad_Index := -1;
      Fault := (Kind => Ok);
      for K in 0 .. Phase_Angle'Length - 1 loop
         declare
            A : constant Real := Phase_Angle (Phase_Angle'First + K);
         begin
            if Zero_Pi_Bad (A) then
               Output (Out_Off + K) := M.Nan;
               if Bad_Index < 0 then
                  Bad_Index := K;
                  Fault :=
                    Invalid ("phase_angle", "must be finite and in [0, pi]");
               end if;
            else
               Output (Out_Off + K) := Fraction_Value (A);
            end if;
         end;
      end loop;
   end Illuminated_Fraction_Batch;

   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Real) return Result
   is
   begin
      if not Is_Finite (Sun_Right_Ascension) then
         return Fail ("sun_right_ascension", "must be finite");
      elsif Latitude_Bad (Sun_Declination) then
         return Fail
           ("sun_declination", "must be finite and in [-pi/2, pi/2]");
      elsif not Is_Finite (Moon_Right_Ascension) then
         return Fail ("moon_right_ascension", "must be finite");
      elsif Latitude_Bad (Moon_Declination) then
         return Fail
           ("moon_declination", "must be finite and in [-pi/2, pi/2]");
      end if;
      declare
         Da : constant Real := Sun_Right_Ascension - Moon_Right_Ascension;
         S0 : constant Real := M.Elementary.Sin (Sun_Declination);
         C0 : constant Real := M.Elementary.Cos (Sun_Declination);
         S  : constant Real := M.Elementary.Sin (Moon_Declination);
         Cm : constant Real := M.Elementary.Cos (Moon_Declination);
         Sa : constant Real := M.Elementary.Sin (Da);
         Ca : constant Real := M.Elementary.Cos (Da);
      begin
         return
           (Ok    => True,
            Value => M.Wrap_Tau (M.Atan2 (C0 * Sa, S0 * Cm - C0 * S * Ca)));
      end;
   end Bright_Limb_Angle;

   --  Numbers with an uncertainty: closed-form derivatives of the same
   --  formulas (as src/illumination.rs); the value is the plain result.

   Inf : constant Real := Real'Last;

   function Bad_Std (S : Real) return Boolean is (not U.Is_Valid_Std (S));

   --  Raises Binding_Error for an error of the plain call.
   procedure Check (P : Result) is
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
   end Check;

   --  Raises Binding_Error "unavailable" when a gradient entry is not finite
   --  for an input with std_dev > 0.
   procedure Check_Slope
     (G : U.Gradient_Array; Sd : U.Gradient_Array; Names : U.Name_Array) is
   begin
      for I in G'Range loop
         if Sd (I) > 0.0 and then not (abs G (I) <= Inf) then
            raise U.Binding_Error with
              "unavailable: no single slope with respect to "
              & Ada.Strings.Fixed.Trim (Names (I), Ada.Strings.Right);
         end if;
      end loop;
   end Check_Slope;

   function Phase_Angle
     (Elongation, Sun_Distance_Km, Moon_Distance_Km : Measured;
      Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Result :=
        Phase_Angle (Elongation.Value, Sun_Distance_Km.Value,
                     Moon_Distance_Km.Value);
   begin
      Check (P);
      declare
         E  : constant Real := Elongation.Value;
         R  : constant Real := Sun_Distance_Km.Value;
         D  : constant Real := Moon_Distance_Km.Value;
         S  : constant Real := M.Elementary.Sin (E);
         Cs : constant Real := M.Elementary.Cos (E);
         Y  : constant Real := R * S;
         X  : constant Real := D - R * Cs;
         H2 : constant Real := X * X + Y * Y;
         X0 : constant U.Gradient_Array (1 .. 3) :=
           [E, R, D];
         Sd : constant U.Gradient_Array (1 .. 3) :=
           [Elongation.Std_Dev, Sun_Distance_Km.Std_Dev,
            Moon_Distance_Km.Std_Dev];
         G  : constant U.Gradient_Array (1 .. 3) :=
           [(X * R * Cs - Y * R * S) / H2, (X * S + Y * Cs) / H2,
            -Y / H2];
         Names : constant U.Name_Array (1 .. 3) :=
           [U.Name_Of ("elongation"), U.Name_Of ("sun_distance_km"),
            U.Name_Of ("moon_distance_km")];
      begin
         for I in Sd'Range loop
            if Bad_Std (Sd (I)) then
               raise U.Binding_Error with
                 "std_dev of " & Ada.Strings.Fixed.Trim
                   (Names (I), Ada.Strings.Right)
                 & " must be finite and at least 0";
            end if;
         end loop;
         Check_Slope (G, Sd, Names);
         return U.Build
           (P.Value, G, X0, Sd, [0.0, 0.0, 0.0], [Pi, Inf, Inf], Names, Corr);
      end;
   end Phase_Angle;

   function Illuminated_Fraction
     (Phase_Angle : Measured; Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Result := Illuminated_Fraction (Phase_Angle.Value);
   begin
      Check (P);
      declare
         A : constant Real := Phase_Angle.Value;
         G : constant U.Gradient_Array (1 .. 1) :=
           [-M.Elementary.Cos (A / 2.0) * M.Elementary.Sin (A / 2.0)];
      begin
         if Bad_Std (Phase_Angle.Std_Dev) then
            raise U.Binding_Error with
              "std_dev of phase_angle must be finite and at least 0";
         end if;
         return U.Build
           (P.Value, G, [A], [Phase_Angle.Std_Dev], [0.0], [Pi],
            [U.Name_Of ("phase_angle")], Corr);
      end;
   end Illuminated_Fraction;

   function Bright_Limb_Angle
     (Sun_Right_Ascension, Sun_Declination,
      Moon_Right_Ascension, Moon_Declination : Measured;
      Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Result :=
        Bright_Limb_Angle
          (Sun_Right_Ascension.Value, Sun_Declination.Value,
           Moon_Right_Ascension.Value, Moon_Declination.Value);
   begin
      Check (P);
      declare
         D0 : constant Real := Sun_Declination.Value;
         D  : constant Real := Moon_Declination.Value;
         Da : constant Real :=
           Sun_Right_Ascension.Value - Moon_Right_Ascension.Value;
         S0 : constant Real := M.Elementary.Sin (D0);
         C0 : constant Real := M.Elementary.Cos (D0);
         S  : constant Real := M.Elementary.Sin (D);
         Cm : constant Real := M.Elementary.Cos (D);
         Sa : constant Real := M.Elementary.Sin (Da);
         Ca : constant Real := M.Elementary.Cos (Da);
         Y  : constant Real := C0 * Sa;
         X  : constant Real := S0 * Cm - C0 * S * Ca;
         H2 : constant Real := X * X + Y * Y;
         G_Ra : constant Real := (X * C0 * Ca - Y * C0 * S * Sa) / H2;
         G  : constant U.Gradient_Array (1 .. 4) :=
           [G_Ra,
            (-X * S0 * Sa - Y * (C0 * Cm + S0 * S * Ca)) / H2,
            -G_Ra,
            Y * (S0 * S + C0 * Cm * Ca) / H2];
         X0 : constant U.Gradient_Array (1 .. 4) :=
           [Sun_Right_Ascension.Value, D0, Moon_Right_Ascension.Value, D];
         Sd : constant U.Gradient_Array (1 .. 4) :=
           [Sun_Right_Ascension.Std_Dev, Sun_Declination.Std_Dev,
            Moon_Right_Ascension.Std_Dev, Moon_Declination.Std_Dev];
         Names : constant U.Name_Array (1 .. 4) :=
           [U.Name_Of ("sun_right_ascension"),
            U.Name_Of ("sun_declination"),
            U.Name_Of ("moon_right_ascension"),
            U.Name_Of ("moon_declination")];
      begin
         for I in Sd'Range loop
            if Bad_Std (Sd (I)) then
               raise U.Binding_Error with
                 "std_dev of " & Ada.Strings.Fixed.Trim
                   (Names (I), Ada.Strings.Right)
                 & " must be finite and at least 0";
            end if;
         end loop;
         Check_Slope (G, Sd, Names);
         return U.Build
           (P.Value, G, X0, Sd, [-Inf, -Half_Pi, -Inf, -Half_Pi],
            [Inf, Half_Pi, Inf, Half_Pi], Names, Corr);
      end;
   end Bright_Limb_Angle;

end Ricemath_Sky.Illumination;
