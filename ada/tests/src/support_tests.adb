with AUnit.Assertions; use AUnit.Assertions;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures; use Fixtures;
with Ricemath_Sky.Math;
package body Support_Tests is
   Table : constant Fixtures.Table := Read ("../tests/fixtures/values.tsv");
   generic
      type Real is digits <>;
   procedure Math_Checks;
   procedure Math_Checks is
      package M is new Ricemath_Sky.Math (Real);
      Pi : constant Real := Real (3.141592653589793);
      Tol : constant Real := 8.0 * Real'Model_Epsilon;
   begin
      Assert (abs (M.Deg_To_Rad (540.0) - Pi) <= Tol, "degrees");
      Assert (abs (M.Deg_To_Rad (-90.0) + Pi / 2.0) <= Tol,
              "negative degrees");
      Assert (abs (M.Wrap_Tau (-Pi / 2.0) - 1.5 * Pi) <= Tol, "wrap");
      Assert (M.Modulo (-5.0, 3.0) = -2.0, "remainder");
      Assert (M.Modulo (5.0, -3.0) = 2.0, "negative divisor");
      Assert (M.Hypot (0.0, 0.0) = 0.0, "zero hypot");
      Assert (M.Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert (M.Atan2 (-0.0, -0.0) = -Pi, "signed atan2");
      Assert (Real'Copy_Sign (1.0, M.Wrap_Tau (-0.0)) < 0.0, "signed wrap");
      Assert (M.Fma (1.0 + 2.0**(-13), 1.0 - 2.0**(-13), -1.0)
              = -2.0**(-26), "fused cancellation");
      Assert (M.Floor (-1.25) = -2.0 and M.Sqrt (4.0) = 2.0, "floor, sqrt");
      Assert (abs (M.Sin (Pi / 2.0) - 1.0) <= Tol, "sin");
      Assert (abs M.Cos (Pi / 2.0) <= Tol and M.Tan (0.0) = 0.0, "cos, tan");
      Assert (abs (M.Asin (1.0) - Pi / 2.0) <= Tol, "asin");
      Assert (abs (M.Atan2 (1.0, -1.0) - 0.75 * Pi) <= Tol, "quadrant");
   end Math_Checks;
   --  Given Go helper inputs, when both types run, then their bounds hold.
   procedure Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Math_Checks (Float);
      procedure Double is new Math_Checks (Long_Float);
   begin
      Single;
      Double;
   end Helpers;
   --  Given every row, when checked, then bounds, errors and absence apply.
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Counts, Bad, Wrapped : Report;
      function Oracle (Tab : Fixtures.Table; R : Row) return Outcome is
         Want : constant String := Field (Tab, R, "error");
         Got : Outcome;
      begin
         if Want = "NoValue" then
            Got.Fault := Ricemath_Sky.No_Value_Error ("test");
         elsif Want /= "-" and Want /= "Absent" then
            Got.Fault := Ricemath_Sky.Invalid (Want (14 .. Want'Last), "test");
         elsif Want = "-" then
            Got.Value := Parse (Field (Tab, R, "o"));
         end if;
         return Got;
      end Oracle;
   begin
      Assert (Natural (Table.Rows.Length) = 3484, "Go reader row count");
      Assert (Natural (Table.Columns.Length) = 15, "Go reader columns");
      for R of Table.Rows loop
         declare
            Got : Outcome := Oracle (Table, R);
            A : constant Numbers := Args (Table, R);
         begin
            Assert (A'Length <= 7, "arguments");
            Check_Row (Table, R, Got, Counts);
            if Got.Value.Kind = Finite then
               Got.Value.Data := Got.Value.Data + Long_Float'Max
                 (0.125, 4.0 * Parse (Field (Table, R, "tol")).Data);
            else
               Got := ((Finite, 0.0), (Kind => Ricemath_Sky.Ok));
            end if;
            Check_Row (Table, R, Got, Bad);
            if Field (Table, R, "period") = "tau"
              and then Parse (Field (Table, R, "tol")).Data > 1.0e-13
            then
               Got := Oracle (Table, R);
               Got.Value.Data := Got.Value.Data + 2.0 * 3.141592653589793;
               Check_Row (Table, R, Got, Wrapped);
            end if;
         end;
      end loop;
      Assert (Counts.Failed = 0 and Bad.Failed = Counts.Rows, "replay bounds");
      Assert (Wrapped.Rows > 0 and Wrapped.Failed = 0, "periodic values");
      Assert (Counts.X_Rows > 0 and Counts.Error_Rows > 0
              and Counts.Absent_Rows > 0, "replay cases");
      Counts := Replay (Table, "tt_from_ut1", Oracle'Access);
      Assert (Counts.Rows > 0 and Counts.Failed = 0, "callback");
   end Replay_Rules;
   --  Given a malformed row, when read, then the error names its line.
   procedure Reader_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : Fixtures.Table;
   begin
      Append_Line (Tab, "# comment", 1);
      Append_Line (Tab, "a" & ASCII.HT & "b", 2);
      Append_Line (Tab, "" & ASCII.HT, 3);
      Assert (Tab.Rows.First_Element.Fields.Element (2) = "", "empty field");
      Assert (Parse ("nan").Kind = Not_A_Number and Parse ("-").Kind = Missing
              and Parse ("inf").Kind = Positive_Infinity
              and Parse ("-inf").Kind = Negative_Infinity, "specials");
      Append_Line (Tab, "bad", 7);
      Assert (False, "bad row accepted");
   exception
      when E : Fixture_Error =>
         Assert (Ada.Strings.Fixed.Index
                   (Ada.Exceptions.Exception_Message (E), "line 7") > 0,
                 "missing line number");
   end Reader_Errors;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Helpers'Unrestricted_Access, "float helpers");
      Register_Routine (T, Replay_Rules'Unrestricted_Access, "fixture replay");
      Register_Routine (T, Reader_Errors'Unrestricted_Access, "reader errors");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Reader, math and replay");
   end Name;
end Support_Tests;
