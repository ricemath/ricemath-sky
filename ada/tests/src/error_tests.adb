with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases.Registration;
with Ricemath_Sky;

package body Error_Tests is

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
      Assert (Version = Cargo_Version, "Version is not the Cargo.toml version");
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

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "error texts equal Rust Display");
      Register_Routine (T, Test_Kinds'Access, "error kinds and edge cases");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Version and errors");
   end Name;

end Error_Tests;
