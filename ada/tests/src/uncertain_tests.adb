with Ada.Exceptions;
with AUnit.Assertions;
with Ricemath_Sky.Types;
with Ricemath_Sky.Refraction;

package body Uncertain_Tests is

   use AUnit.Assertions;

   package Sky is new Ricemath_Sky.Types (Long_Float);
   package R is new Ricemath_Sky.Refraction (Long_Float, Sky);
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
      Zero   : constant Long_Float := Long_Float (Boolean'Pos (False));
      Bad    : constant array (1 .. 3) of Long_Float :=
        (-1.0, 1.0 / Zero, Zero / Zero);
   begin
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

   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Plain_And_Value'Unrestricted_Access, "plain and value");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Near_Limit'Unrestricted_Access, "near limit");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors'Unrestricted_Access, "errors");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain refraction");
   end Name;

end Uncertain_Tests;
