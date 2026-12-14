with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Sky;

--  Read the shared tables without changing their fields.
package Fixture_Reader
  with SPARK_Mode => Off  --  Test data uses containers and IEEE special values.
is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Fields.Vector;
   package Row_Vectors is new Ada.Containers.Vectors (Positive, Fields.Vector);

   type Table is record
      Columns : Fields.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   Parse_Error : exception;

   --  Line_Number counts comment lines as well as data lines.
   procedure Add_Line
     (Data : in out Table; Line : String; Line_Number : Positive);
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Natural;
   function Field (Row : Fields.Vector; Index : Positive) return String;
   function Number (Text : String) return Long_Float;

   type Optional_Value (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;
         when False =>
            null;
      end case;
   end record;

   function Optional_Number (Text : String) return Optional_Value;

   type Outcome is record
      Fault  : Ricemath_Sky.Error;
      Result : Optional_Value;
   end record;

   type Report is record
      Rows, Error_Rows, Absent_Rows, X_Rows, Failures : Natural := 0;
      Worst : Long_Float := 0.0;
   end record;

   --  The routes O and X use the bounds in tests/common/mod.rs.
   generic
      with function Call (Row : Fields.Vector) return Outcome;
   function Replay (Data : Table; Function_Name : String) return Report;
end Fixture_Reader;
