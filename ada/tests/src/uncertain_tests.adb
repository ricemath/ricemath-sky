with Ada.Exceptions;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Sky.Types;
with Ricemath_Sky.Refraction;
with Ricemath_Sky.Time;

package body Uncertain_Tests is

   use AUnit.Assertions;

   package Sky is new Ricemath_Sky.Types (Long_Float);
   package R is new Ricemath_Sky.Refraction (Long_Float, Sky);
   package Tm is new Ricemath_Sky.Time (Long_Float, Sky);
   use R.U;

   --  Plain literals still compile (no qualified expression) and the
   --  uncertain value has the bits of the plain value.
   procedure Test_Plain_And_Value (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Plain : constant R.Result :=
        R.Refraction_From_Apparent (0.1, 1010.0, 10.0);
      Unc   : constant R.Propagated :=
        R.Refraction_From_Apparent ((0.1, 0.0), (1010.0, 0.0), (10.0, 0.0));
      Two   : constant R.Propagated :=
        R.Refraction_From_True ((0.1, 0.001), (1010.0, 1.0), (10.0, 0.5));
   begin
      Assert (Plain.Ok and then Value (Unc) = Plain.Value, "same bits");
      Assert (Unc.Std_Dev = 0.0, "exact inputs give std_dev 0");
      Assert (Two.Std_Dev > 0.0 and then Image (Two.Note) = "",
              "std_dev positive and no note: " & Image (Two.Note));
   end Test_Plain_And_Value;

   procedure Test_Near_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P : constant R.Propagated :=
        R.Refraction_From_Apparent ((0.1, 0.001), (1.0, 1.0), (10.0, 0.5));
   begin
      Assert (Image (P.Note) = "near_limit: pressure_hpa",
              "near_limit names the input: " & Image (P.Note));
      Assert (Value (P) >= 0.0, "full result");
   end Test_Near_Limit;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Raised : Boolean := False;
      Bad    : array (1 .. 3) of Long_Float := [-1.0, 0.0, 0.0];
   begin
      Bad (2) := 1.0 / Bad (3);
      Bad (3) := Bad (3) / Bad (3);
      for B of Bad loop
         Raised := False;
         begin
            declare
               P : constant R.Propagated :=
                 R.Refraction_From_True ((0.1, B), (1010.0, 0.0), (10.0, 0.0));
            begin
               Assert (Value (P) < 0.0, "unreachable");
            end;
         exception
            when E : Binding_Error =>
               Raised := True;
               Assert (Ada.Exceptions.Exception_Message (E) (1 .. 11)
                       = "std_dev of ", "names std_dev");
         end;
         Assert (Raised, "bad std_dev raises");
      end loop;
      Raised := False;
      begin
         declare
            P : constant R.Propagated :=
              R.Refraction_From_True ((5.0, 0.0), (1010.0, 0.0), (10.0, 0.0));
         begin
            Assert (Value (P) < 0.0, "unreachable");
         end;
      exception
         when Binding_Error => Raised := True;
      end;
      Assert (Raised, "core error raises");
   end Test_Errors;

   function Sqrt_Of (X : Long_Float) return Long_Float is
      package E is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   begin
      return E.Sqrt (X);
   end Sqrt_Of;

   --  Time overloads: same bits as the plain call, exact gradient, one
   --  correlated case, one seam case, one near-limit case.
   procedure Test_Time (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Tm.U.Note_Kind;
      Jd   : constant Long_Float := 2_451_545.0;
      Plain : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd, 69.0);
      Unc  : constant Tm.Propagated :=
        Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 2.0));
      Cor  : constant Tm.Propagated :=
        Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 86_400.0),
                        [[1.0, 1.0], [1.0, 1.0]]);
      Dt   : constant Tm.Propagated := Tm.Delta_T ((2020.0, 0.5));
      Pj   : constant Tm.Real_Results.Result := Tm.Julian_Day (2000, 1, 1.5);
      Uj   : constant Tm.Propagated := Tm.Julian_Day (2000, 1, (1.5, 0.01));
      Raised : Boolean := False;
   begin
      Assert (Plain.Ok and then Tm.U.Value (Unc) = Plain.Value, "bits");
      Assert (Unc.Gradient (1) = 1.0
              and then Unc.Gradient (2) = 1.0 / 86_400.0,
              "gradient of tt_from_ut1");
      Assert (abs (Unc.Std_Dev - Sqrt_Of (0.25 + 4.0 / 86_400.0 ** 2))
              < 1.0E-12, "std_dev independent");
      Assert (abs (Cor.Std_Dev - 1.5) < 1.0E-12, "full correlation: sum");
      Assert (Unc.Note.Kind = Tm.U.None, "no note");
      Assert (abs (Dt.Gradient (1) - 0.545_73)
                  < 1.0E-12
              and then abs (Dt.Std_Dev - 0.272_865) < 1.0E-12,
              "delta_t slope");
      Assert (Pj.Ok and then Tm.U.Value (Uj) = Pj.Value
              and then Uj.Gradient (1) = 1.0 and then Uj.Std_Dev = 0.01,
              "julian_day");
      --  Near limit: the year range edge.
      Assert (Tm.U.Image (Tm.Delta_T ((9999.0, 1.0)).Note)
              = "near_limit: year", "near limit year");
      --  Seam: the step at 1900 is a jump, so the value is unavailable.
      begin
         declare
            S : constant Tm.Propagated := Tm.Delta_T ((1900.0, 0.5));
         begin
            Assert (S.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Tm.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "jump at the 1900 seam");
      --  A bad correlation matrix raises.
      Raised := False;
      begin
         declare
            S : constant Tm.Propagated :=
              Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 2.0),
                              [[1.0, 2.0], [2.0, 1.0]]);
         begin
            Assert (S.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Tm.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "bad correlation raises");
   end Test_Time;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Plain_And_Value'Unrestricted_Access, "plain and value");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Near_Limit'Unrestricted_Access, "near limit");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors'Unrestricted_Access, "errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Time'Unrestricted_Access, "time overloads");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain refraction");
   end Name;

end Uncertain_Tests;
