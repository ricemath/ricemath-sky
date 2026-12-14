with Ada.Strings.Fixed;
with Ada.Exceptions;
with Fixture_Reader;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Sky;

package body Error_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating values.
is

   use AUnit.Assertions;
   use Ricemath_Sky;

   --  The value of the first version line of Cargo.toml, read from the
   --  folder above the one where the gate runs the tests.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Key  : constant String := "version = """;
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return
                 Ada.Strings.Fixed.Trim
                   (Line (Line'First + Key'Length .. Line'Last - 1),
                    Ada.Strings.Both);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Error_Text (Invalid ("jd_tt", "must be finite"))
         = "invalid input jd_tt: must be finite",
         "invalid input text");
      Assert
        (Error_Text (No_Value_Error ("no finite position"))
         = "no value: no finite position",
         "no value text");
      Assert
        (Error_Text (No_Convergence_Error ("bisection"))
         = "no convergence: bisection",
         "no convergence text");
   end Test_Texts;

   procedure Test_Kinds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error := Invalid ("latitude", "x");
   begin
      Assert (E.Kind = Invalid_Input, "kind of an invalid input");
      Assert (Image (E.Name) = "latitude", "name of an invalid input");
      Assert (No_Value_Error ("a").Kind = No_Value, "kind no value");
      Assert
        (No_Convergence_Error ("a").Kind = No_Convergence,
         "kind no convergence");
      Assert (Error_Text (Invalid ("", "")) = "invalid input : ", "empty");
   end Test_Kinds;

   --  Given the shared fixture, when read, then its count equals the Go test.
   procedure Test_Fixture (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("../tests/fixtures/values.tsv");
   begin
      Assert (Natural (Table.Rows.Length) = 3484, "Go reader row count");
      Assert (Fixture_Reader.Column (Table, "function") = 1, "first column");
      Assert (Fixture_Reader.Column (Table, "x") = 15, "last column");
      Assert (Fixture_Reader.Column (Table, "missing") = 0, "missing column");
      Assert
        (Fixture_Reader.Field (Table.Rows.First_Element, 1) = "julian_day",
         "first function");
   end Test_Fixture;

   --  Given bad input, when parsed, then the error names the physical line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : Fixture_Reader.Table;
      Raised : Boolean := False;
   begin
      Fixture_Reader.Add_Line (Table, "# comment", 1);
      Fixture_Reader.Add_Line (Table, "a" & ASCII.HT & "b", 2);
      begin
         Fixture_Reader.Add_Line (Table, "one", 3);
      exception
         when E : Fixture_Reader.Parse_Error =>
            Raised := Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3") > 0;
      end;
      Assert (Raised, "bad row must name line 3");
      Fixture_Reader.Add_Line (Table, ASCII.HT & "", 4);
      Assert
        (Fixture_Reader.Field (Table.Rows.First_Element, 1) = ""
         and then Fixture_Reader.Field (Table.Rows.First_Element, 2) = "",
         "empty fields must remain present");
   end Test_Bad_Row;

   --  Given special numbers, when parsed, then their IEEE values survive.
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Nan : constant Long_Float := Number ("nan");
   begin
      Assert (Nan /= Nan, "NaN");
      Assert (Number ("inf") > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf") < Long_Float'First, "negative infinity");
      Assert (Number ("1.25") = 1.25, "decimal value");
      Assert (not Optional_Number ("-").Present, "absent value");
      Assert (Optional_Number ("0").Present, "present zero");
   end Test_Numbers;

   --  Given replay rows, when callbacks vary, then each route rejects errors.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Data : Table;
      Bad  : Boolean := False;
      function Call (Row : Fields.Vector) return Outcome is
         Text : constant String := Field (Row, Column (Data, "error"));
      begin
         if Bad then
            return (Fault => (Kind => Ok),
                    Result => (Present => True, Value => 99.0));
         elsif Text = "Absent" then
            return (Fault => (Kind => Ok), Result => (Present => False));
         elsif Text = "NoValue" then
            return (Fault => No_Value_Error ("test"),
                    Result => (Present => False));
         elsif Text = "InvalidInput:arg" then
            return (Fault => Invalid ("arg", "test"),
                    Result => (Present => False));
         end if;
         return (Fault => (Kind => Ok),
                 Result => (Present => True, Value => 0.0));
      end Call;
      function Run is new Replay (Call);
      R : Report;
      Tab : constant Character := ASCII.HT;
      package Float_Text is new Ada.Text_IO.Float_IO (Long_Float);
      Tau_Text : String (1 .. 40);
   begin
      Add_Line (Data, "function" & Tab & "error" & Tab & "o" & Tab &
                "tol" & Tab & "period" & Tab & "x", 1);
      Add_Line (Data, "test" & Tab & "-" & Tab & "0" & Tab & "0" & Tab &
                "tau" & Tab & "0", 2);
      Add_Line (Data, "test" & Tab & "Absent" & Tab & "-" & Tab & "-" &
                Tab & "-" & Tab & "-", 3);
      Add_Line (Data, "test" & Tab & "NoValue" & Tab & "-" & Tab & "-" &
                Tab & "-" & Tab & "-", 4);
      Add_Line (Data, "test" & Tab & "InvalidInput:arg" & Tab & "-" & Tab &
                "-" & Tab & "-" & Tab & "-", 5);
      R := Run (Data, "test");
      Assert (R.Rows = 4 and then R.Failures = 0, "correct replay");
      Assert (R.Error_Rows = 2 and then R.Absent_Rows = 1, "error counts");
      Assert (R.X_Rows = 1 and then R.Worst = 0.0, "route X counts");
      Bad := True;
      R := Run (Data, "test");
      Assert (R.Failures = 5, "wrong callbacks must fail every check");
      Bad := False;
      Data.Rows.Clear;
      Add_Line (Data, "test" & Tab & "-" & Tab & "0.25" & Tab & "0.25" &
                Tab & "-" & Tab & "0.5", 6);
      Add_Line (Data, "test" & Tab & "-" & Tab & "nan" & Tab & "1" &
                Tab & "tau" & Tab & "-", 7);
      R := Run (Data, "test");
      Assert (R.Failures = 1 and then R.Worst = 1.0, "bounds and NaN");
      Data.Rows.Clear;
      Float_Text.Put (Tau_Text, 2.0 * 3.141592653589793, Aft => 17, Exp => 0);
      Add_Line (Data, "test" & Tab & "-" & Tab & Tau_Text & Tab & "0" &
                Tab & "tau" & Tab & "-", 8);
      R := Run (Data, "test");
      Assert (R.Failures = 0, "one turn must wrap to zero");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "replay guards");
      Register_Routine (T, Test_Fixture'Access, "fixture row count");
      Register_Routine
        (T, Test_Bad_Row'Access, "bad row line and empty fields");
      Register_Routine (T, Test_Numbers'Access, "fixture numbers");
      Register_Routine (T, Test_Version'Access, "version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Kinds'Access, "error kinds and edge cases");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Version and errors");
   end Name;

end Error_Tests;
