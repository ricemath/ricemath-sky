with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Sky;

--  Test support for the shared TSV format. Specials stay tagged so validity
--  checks do not reject NaN inputs before a core function can inspect them.
package Fixtures
  with SPARK_Mode => Off  --  replay compares float values
is
   Fixture_Error : exception;
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Fields : Strings.Vector;
      Line   : Positive;
   end record;
   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Strings.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   procedure Append_Line (T : in out Table; Text : String; Line : Positive);
   function Read (Path : String) return Table;
   function Col (T : Table; Name : String) return Natural;
   function Field (T : Table; R : Row; Name : String) return String;

   type Number_Kind is
     (Finite, Not_A_Number, Positive_Infinity, Negative_Infinity, Missing);
   type Number is record
      Kind : Number_Kind := Missing;
      Data : Long_Float := 0.0;
   end record;
   function Parse (Text : String; Line : Positive := 1) return Number;
   type Numbers is array (Positive range <>) of Number;
   function Args (T : Table; R : Row) return Numbers;

   type Outcome is record
      Value : Number;
      Fault : Ricemath_Sky.Error;
   end record;
   type Report is record
      Rows, Error_Rows, Absent_Rows, X_Rows, Failed : Natural := 0;
      Worst : Long_Float := 0.0;
   end record;
   function Difference (Y, O : Long_Float; Period : String) return Long_Float;
   --  Check one result, including error kind, field name and event absence.
   procedure Check_Row
     (T : Table; R : Row; Got : Outcome; Counts : in out Report);
   --  Run every row of a function. A mismatch raises an error with its line.
   function Replay
     (T : Table; Func : String;
      Call : not null access function (T : Table; R : Row) return Outcome)
      return Report;
end Fixtures;
