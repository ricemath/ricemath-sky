with AUnit.Assertions; use AUnit.Assertions;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures;
with Ricemath_Sky.Math;

package body Support_Tests is
   package M is new Ricemath_Sky.Math (Long_Float);
   package F is new Ricemath_Sky.Math (Float);

   --  Given the shared TSV, when read, then its shape equals the Go reader.
   procedure Reader (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("tests/fixtures/values.tsv");
   begin
      Assert (Natural (Table.Rows.Length) = 3484, "Go row count");
      Assert (Natural (Table.Columns.Length) = 15, "Go column count");
      Assert (Fixtures.Col (Table, "function") = 1, "named column");
      Assert (Fixtures.Col (Table, "x") = 15, "last column");
      Assert (Fixtures.Col (Table, "missing") = 0, "missing column");
   end Reader;

   --  Given malformed rows, when parsed, then the error names the line.
   procedure Bad_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : Fixtures.Table;
      Tab : constant Character := ASCII.HT;
      procedure Reject (Line : String) is
      begin
         Fixtures.Append_Line (Table, Line, 7);
         Assert (False, "bad row accepted");
      exception
         when E : Fixtures.Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 7") > 0,
               "missing line number");
      end Reject;
   begin
      Fixtures.Append_Line (Table, "# comment", 1);
      Fixtures.Append_Line (Table, "a" & Tab & "b", 2);
      Reject ("1");
      Reject ("1" & Tab & "2" & Tab & "3");
      Fixtures.Append_Line (Table, Tab & "", 8);
      Assert (Table.Rows.First_Element.Fields.Element (1) = "",
              "empty field lost");
      Assert (Fixtures.Parse ("nan").Kind = Fixtures.Not_A_Number, "NaN");
      Assert (Fixtures.Parse ("inf").Kind = Fixtures.Positive_Infinity, "inf");
      Assert (Fixtures.Parse ("-inf").Kind = Fixtures.Negative_Infinity,
              "negative inf");
      Assert (Fixtures.Parse ("-").Kind = Fixtures.Missing, "absent");
      Assert (Fixtures.Parse ("1.25").Data = 1.25, "decimal");
   end Bad_Rows;

   --  Given Go helper inputs, when evaluated, then the tolerance is met.
   procedure Math_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pi : constant Long_Float := 3.141592653589793;
   begin
      Assert (abs (M.Deg_To_Rad (540.0) - Pi) <= 4.0 * 2.0**(-52),
              "degrees");
      Assert (abs (M.Deg_To_Rad (-90.0) + Pi / 2.0) < 1.0e-15,
              "negative degrees");
      Assert (abs (M.Wrap_Tau (-Pi / 2.0) - 1.5 * Pi) < 2.0e-15,
              "wrap");
      Assert (F.Deg_To_Rad (540.0) = Float (Pi), "Float instance");
      Assert (M.Modulo (1.0e300, 360.0) < 360.0, "large remainder");
      Assert (M.Modulo (-5.0, 3.0) = -2.0, "remainder sign");
      Assert (M.Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert (M.Hypot (1.0e300, 1.0e300) < Long_Float'Last,
              "hypot overflow");
      Assert (M.Floor (-1.25) = -2.0, "floor");
      Assert (M.Sqrt (4.0) = 2.0, "sqrt");
      Assert (abs (M.Sin (Pi / 2.0) - 1.0) < 1.0e-15, "sin");
      Assert (abs M.Cos (Pi / 2.0) < 1.0e-15, "cos");
      Assert (abs M.Tan (0.0) < 1.0e-15, "tan");
      Assert (abs (M.Asin (1.0) - Pi / 2.0) < 1.0e-15, "asin");
      Assert (abs (M.Atan2 (1.0, -1.0) - 0.75 * Pi) < 1.0e-15,
              "atan2 quadrant");
   end Math_Helpers;

   overriding
   procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Reader'Unrestricted_Access, "fixture shape");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Bad_Rows'Unrestricted_Access, "bad rows and numbers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Math_Helpers'Unrestricted_Access, "float helpers");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Reader, math and replay");
   end Name;
end Support_Tests;
