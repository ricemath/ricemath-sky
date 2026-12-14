with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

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
end Fixture_Reader;
