pragma Warnings (Off);
pragma Ada_95;
with System;
with System.Parameters;
with System.Secondary_Stack;
package ada_main is

   gnat_argc : Integer;
   gnat_argv : System.Address;
   gnat_envp : System.Address;

   pragma Import (C, gnat_argc);
   pragma Import (C, gnat_argv);
   pragma Import (C, gnat_envp);

   gnat_exit_status : Integer;
   pragma Import (C, gnat_exit_status);

   GNAT_Version : constant String :=
                    "GNAT Version: 14.3.0" & ASCII.NUL;
   pragma Export (C, GNAT_Version, "__gnat_version");

   GNAT_Version_Address : constant System.Address := GNAT_Version'Address;
   pragma Export (C, GNAT_Version_Address, "__gnat_version_address");

   Ada_Main_Program_Name : constant String := "_ada_sky_example_main" & ASCII.NUL;
   pragma Export (C, Ada_Main_Program_Name, "__gnat_ada_main_program_name");

   procedure adainit;
   pragma Export (C, adainit, "adainit");

   procedure adafinal;
   pragma Export (C, adafinal, "adafinal");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer;
   pragma Export (C, main, "main");

   type Version_32 is mod 2 ** 32;
   u00001 : constant Version_32 := 16#af58445a#;
   pragma Export (C, u00001, "sky_example_mainB");
   u00002 : constant Version_32 := 16#30305195#;
   pragma Export (C, u00002, "system__standard_libraryB");
   u00003 : constant Version_32 := 16#0626cc96#;
   pragma Export (C, u00003, "system__standard_libraryS");
   u00004 : constant Version_32 := 16#76789da1#;
   pragma Export (C, u00004, "adaS");
   u00005 : constant Version_32 := 16#a201b8c5#;
   pragma Export (C, u00005, "ada__strings__text_buffersB");
   u00006 : constant Version_32 := 16#a7cfd09b#;
   pragma Export (C, u00006, "ada__strings__text_buffersS");
   u00007 : constant Version_32 := 16#e6d4fa36#;
   pragma Export (C, u00007, "ada__stringsS");
   u00008 : constant Version_32 := 16#14286b0f#;
   pragma Export (C, u00008, "systemS");
   u00009 : constant Version_32 := 16#c71e6c8a#;
   pragma Export (C, u00009, "system__exception_tableB");
   u00010 : constant Version_32 := 16#99031d16#;
   pragma Export (C, u00010, "system__exception_tableS");
   u00011 : constant Version_32 := 16#fd5f5f4c#;
   pragma Export (C, u00011, "system__soft_linksB");
   u00012 : constant Version_32 := 16#d16573bf#;
   pragma Export (C, u00012, "system__soft_linksS");
   u00013 : constant Version_32 := 16#c6762a49#;
   pragma Export (C, u00013, "system__secondary_stackB");
   u00014 : constant Version_32 := 16#2eda6d4e#;
   pragma Export (C, u00014, "system__secondary_stackS");
   u00015 : constant Version_32 := 16#9a5d1b93#;
   pragma Export (C, u00015, "ada__exceptionsB");
   u00016 : constant Version_32 := 16#f0e06e51#;
   pragma Export (C, u00016, "ada__exceptionsS");
   u00017 : constant Version_32 := 16#0740df23#;
   pragma Export (C, u00017, "ada__exceptions__last_chance_handlerB");
   u00018 : constant Version_32 := 16#a028f72d#;
   pragma Export (C, u00018, "ada__exceptions__last_chance_handlerS");
   u00019 : constant Version_32 := 16#268dd43d#;
   pragma Export (C, u00019, "system__exceptionsS");
   u00020 : constant Version_32 := 16#69416224#;
   pragma Export (C, u00020, "system__exceptions__machineB");
   u00021 : constant Version_32 := 16#46355a4a#;
   pragma Export (C, u00021, "system__exceptions__machineS");
   u00022 : constant Version_32 := 16#7706238d#;
   pragma Export (C, u00022, "system__exceptions_debugB");
   u00023 : constant Version_32 := 16#2426335c#;
   pragma Export (C, u00023, "system__exceptions_debugS");
   u00024 : constant Version_32 := 16#36b7284e#;
   pragma Export (C, u00024, "system__img_intS");
   u00025 : constant Version_32 := 16#f2c63a02#;
   pragma Export (C, u00025, "ada__numericsS");
   u00026 : constant Version_32 := 16#174f5472#;
   pragma Export (C, u00026, "ada__numerics__big_numbersS");
   u00027 : constant Version_32 := 16#ee021456#;
   pragma Export (C, u00027, "system__unsigned_typesS");
   u00028 : constant Version_32 := 16#d8f6bfe7#;
   pragma Export (C, u00028, "system__storage_elementsS");
   u00029 : constant Version_32 := 16#5c7d9c20#;
   pragma Export (C, u00029, "system__tracebackB");
   u00030 : constant Version_32 := 16#92b29fb2#;
   pragma Export (C, u00030, "system__tracebackS");
   u00031 : constant Version_32 := 16#5f6b6486#;
   pragma Export (C, u00031, "system__traceback_entriesB");
   u00032 : constant Version_32 := 16#dc34d483#;
   pragma Export (C, u00032, "system__traceback_entriesS");
   u00033 : constant Version_32 := 16#b27c8a69#;
   pragma Export (C, u00033, "system__traceback__symbolicB");
   u00034 : constant Version_32 := 16#140ceb78#;
   pragma Export (C, u00034, "system__traceback__symbolicS");
   u00035 : constant Version_32 := 16#179d7d28#;
   pragma Export (C, u00035, "ada__containersS");
   u00036 : constant Version_32 := 16#701f9d88#;
   pragma Export (C, u00036, "ada__exceptions__tracebackB");
   u00037 : constant Version_32 := 16#26ed0985#;
   pragma Export (C, u00037, "ada__exceptions__tracebackS");
   u00038 : constant Version_32 := 16#9111f9c1#;
   pragma Export (C, u00038, "interfacesS");
   u00039 : constant Version_32 := 16#0390ef72#;
   pragma Export (C, u00039, "interfaces__cB");
   u00040 : constant Version_32 := 16#8e542f5c#;
   pragma Export (C, u00040, "interfaces__cS");
   u00041 : constant Version_32 := 16#3007a9ef#;
   pragma Export (C, u00041, "system__parametersB");
   u00042 : constant Version_32 := 16#b586c053#;
   pragma Export (C, u00042, "system__parametersS");
   u00043 : constant Version_32 := 16#0978786d#;
   pragma Export (C, u00043, "system__bounded_stringsB");
   u00044 : constant Version_32 := 16#63d54a16#;
   pragma Export (C, u00044, "system__bounded_stringsS");
   u00045 : constant Version_32 := 16#0b355bcd#;
   pragma Export (C, u00045, "system__crtlS");
   u00046 : constant Version_32 := 16#a604bd9c#;
   pragma Export (C, u00046, "system__dwarf_linesB");
   u00047 : constant Version_32 := 16#f38e5e19#;
   pragma Export (C, u00047, "system__dwarf_linesS");
   u00048 : constant Version_32 := 16#5b4659fa#;
   pragma Export (C, u00048, "ada__charactersS");
   u00049 : constant Version_32 := 16#9de61c25#;
   pragma Export (C, u00049, "ada__characters__handlingB");
   u00050 : constant Version_32 := 16#729cc5db#;
   pragma Export (C, u00050, "ada__characters__handlingS");
   u00051 : constant Version_32 := 16#cde9ea2d#;
   pragma Export (C, u00051, "ada__characters__latin_1S");
   u00052 : constant Version_32 := 16#c5e1e773#;
   pragma Export (C, u00052, "ada__strings__mapsB");
   u00053 : constant Version_32 := 16#6feaa257#;
   pragma Export (C, u00053, "ada__strings__mapsS");
   u00054 : constant Version_32 := 16#b451a498#;
   pragma Export (C, u00054, "system__bit_opsB");
   u00055 : constant Version_32 := 16#d9dbc733#;
   pragma Export (C, u00055, "system__bit_opsS");
   u00056 : constant Version_32 := 16#b459efcb#;
   pragma Export (C, u00056, "ada__strings__maps__constantsS");
   u00057 : constant Version_32 := 16#a0d3d22b#;
   pragma Export (C, u00057, "system__address_imageB");
   u00058 : constant Version_32 := 16#b5c4f635#;
   pragma Export (C, u00058, "system__address_imageS");
   u00059 : constant Version_32 := 16#7da15eb1#;
   pragma Export (C, u00059, "system__img_unsS");
   u00060 : constant Version_32 := 16#20ec7aa3#;
   pragma Export (C, u00060, "system__ioB");
   u00061 : constant Version_32 := 16#8a6a9c40#;
   pragma Export (C, u00061, "system__ioS");
   u00062 : constant Version_32 := 16#e15ca368#;
   pragma Export (C, u00062, "system__mmapB");
   u00063 : constant Version_32 := 16#da9a152c#;
   pragma Export (C, u00063, "system__mmapS");
   u00064 : constant Version_32 := 16#367911c4#;
   pragma Export (C, u00064, "ada__io_exceptionsS");
   u00065 : constant Version_32 := 16#dd82c35a#;
   pragma Export (C, u00065, "system__mmap__os_interfaceB");
   u00066 : constant Version_32 := 16#37fd3b64#;
   pragma Export (C, u00066, "system__mmap__os_interfaceS");
   u00067 : constant Version_32 := 16#c8a05a18#;
   pragma Export (C, u00067, "system__mmap__unixS");
   u00068 : constant Version_32 := 16#29c68ba2#;
   pragma Export (C, u00068, "system__os_libB");
   u00069 : constant Version_32 := 16#ee44bb50#;
   pragma Export (C, u00069, "system__os_libS");
   u00070 : constant Version_32 := 16#94d23d25#;
   pragma Export (C, u00070, "system__atomic_operations__test_and_setB");
   u00071 : constant Version_32 := 16#57acee8e#;
   pragma Export (C, u00071, "system__atomic_operations__test_and_setS");
   u00072 : constant Version_32 := 16#d34b112a#;
   pragma Export (C, u00072, "system__atomic_operationsS");
   u00073 : constant Version_32 := 16#553a519e#;
   pragma Export (C, u00073, "system__atomic_primitivesB");
   u00074 : constant Version_32 := 16#5f776048#;
   pragma Export (C, u00074, "system__atomic_primitivesS");
   u00075 : constant Version_32 := 16#b98923bf#;
   pragma Export (C, u00075, "system__case_utilB");
   u00076 : constant Version_32 := 16#db3bbc5a#;
   pragma Export (C, u00076, "system__case_utilS");
   u00077 : constant Version_32 := 16#256dbbe5#;
   pragma Export (C, u00077, "system__stringsB");
   u00078 : constant Version_32 := 16#8faa6b17#;
   pragma Export (C, u00078, "system__stringsS");
   u00079 : constant Version_32 := 16#edf7b7b1#;
   pragma Export (C, u00079, "system__object_readerB");
   u00080 : constant Version_32 := 16#87571f07#;
   pragma Export (C, u00080, "system__object_readerS");
   u00081 : constant Version_32 := 16#75406883#;
   pragma Export (C, u00081, "system__val_lliS");
   u00082 : constant Version_32 := 16#838eea00#;
   pragma Export (C, u00082, "system__val_lluS");
   u00083 : constant Version_32 := 16#47d9a892#;
   pragma Export (C, u00083, "system__sparkS");
   u00084 : constant Version_32 := 16#a571a4dc#;
   pragma Export (C, u00084, "system__spark__cut_operationsB");
   u00085 : constant Version_32 := 16#629c0fb7#;
   pragma Export (C, u00085, "system__spark__cut_operationsS");
   u00086 : constant Version_32 := 16#1bac5121#;
   pragma Export (C, u00086, "system__val_utilB");
   u00087 : constant Version_32 := 16#b851cf14#;
   pragma Export (C, u00087, "system__val_utilS");
   u00088 : constant Version_32 := 16#bad10b33#;
   pragma Export (C, u00088, "system__exception_tracesB");
   u00089 : constant Version_32 := 16#f8b00269#;
   pragma Export (C, u00089, "system__exception_tracesS");
   u00090 : constant Version_32 := 16#fd158a37#;
   pragma Export (C, u00090, "system__wch_conB");
   u00091 : constant Version_32 := 16#cd2b486c#;
   pragma Export (C, u00091, "system__wch_conS");
   u00092 : constant Version_32 := 16#5c289972#;
   pragma Export (C, u00092, "system__wch_stwB");
   u00093 : constant Version_32 := 16#e03a646d#;
   pragma Export (C, u00093, "system__wch_stwS");
   u00094 : constant Version_32 := 16#7cd63de5#;
   pragma Export (C, u00094, "system__wch_cnvB");
   u00095 : constant Version_32 := 16#cbeb821c#;
   pragma Export (C, u00095, "system__wch_cnvS");
   u00096 : constant Version_32 := 16#e538de43#;
   pragma Export (C, u00096, "system__wch_jisB");
   u00097 : constant Version_32 := 16#7e5ce036#;
   pragma Export (C, u00097, "system__wch_jisS");
   u00098 : constant Version_32 := 16#0286ce9f#;
   pragma Export (C, u00098, "system__soft_links__initializeB");
   u00099 : constant Version_32 := 16#2ed17187#;
   pragma Export (C, u00099, "system__soft_links__initializeS");
   u00100 : constant Version_32 := 16#8599b27b#;
   pragma Export (C, u00100, "system__stack_checkingB");
   u00101 : constant Version_32 := 16#d3777e19#;
   pragma Export (C, u00101, "system__stack_checkingS");
   u00102 : constant Version_32 := 16#8b7604c4#;
   pragma Export (C, u00102, "ada__strings__utf_encodingB");
   u00103 : constant Version_32 := 16#c9e86997#;
   pragma Export (C, u00103, "ada__strings__utf_encodingS");
   u00104 : constant Version_32 := 16#bb780f45#;
   pragma Export (C, u00104, "ada__strings__utf_encoding__stringsB");
   u00105 : constant Version_32 := 16#b85ff4b6#;
   pragma Export (C, u00105, "ada__strings__utf_encoding__stringsS");
   u00106 : constant Version_32 := 16#d1d1ed0b#;
   pragma Export (C, u00106, "ada__strings__utf_encoding__wide_stringsB");
   u00107 : constant Version_32 := 16#5678478f#;
   pragma Export (C, u00107, "ada__strings__utf_encoding__wide_stringsS");
   u00108 : constant Version_32 := 16#c2b98963#;
   pragma Export (C, u00108, "ada__strings__utf_encoding__wide_wide_stringsB");
   u00109 : constant Version_32 := 16#d7af3358#;
   pragma Export (C, u00109, "ada__strings__utf_encoding__wide_wide_stringsS");
   u00110 : constant Version_32 := 16#0d5e09a4#;
   pragma Export (C, u00110, "ada__tagsB");
   u00111 : constant Version_32 := 16#2a9756e0#;
   pragma Export (C, u00111, "ada__tagsS");
   u00112 : constant Version_32 := 16#3548d972#;
   pragma Export (C, u00112, "system__htableB");
   u00113 : constant Version_32 := 16#95f133e4#;
   pragma Export (C, u00113, "system__htableS");
   u00114 : constant Version_32 := 16#1f1abe38#;
   pragma Export (C, u00114, "system__string_hashB");
   u00115 : constant Version_32 := 16#32b4b39b#;
   pragma Export (C, u00115, "system__string_hashS");
   u00116 : constant Version_32 := 16#2170d2a2#;
   pragma Export (C, u00116, "ada__text_ioB");
   u00117 : constant Version_32 := 16#0277f011#;
   pragma Export (C, u00117, "ada__text_ioS");
   u00118 : constant Version_32 := 16#b4f41810#;
   pragma Export (C, u00118, "ada__streamsB");
   u00119 : constant Version_32 := 16#67e31212#;
   pragma Export (C, u00119, "ada__streamsS");
   u00120 : constant Version_32 := 16#05222263#;
   pragma Export (C, u00120, "system__put_imagesB");
   u00121 : constant Version_32 := 16#08866c10#;
   pragma Export (C, u00121, "system__put_imagesS");
   u00122 : constant Version_32 := 16#22b9eb9f#;
   pragma Export (C, u00122, "ada__strings__text_buffers__utilsB");
   u00123 : constant Version_32 := 16#89062ac3#;
   pragma Export (C, u00123, "ada__strings__text_buffers__utilsS");
   u00124 : constant Version_32 := 16#1cacf006#;
   pragma Export (C, u00124, "interfaces__c_streamsB");
   u00125 : constant Version_32 := 16#d07279c2#;
   pragma Export (C, u00125, "interfaces__c_streamsS");
   u00126 : constant Version_32 := 16#f74fab1c#;
   pragma Export (C, u00126, "system__file_ioB");
   u00127 : constant Version_32 := 16#72673e49#;
   pragma Export (C, u00127, "system__file_ioS");
   u00128 : constant Version_32 := 16#86c56e5a#;
   pragma Export (C, u00128, "ada__finalizationS");
   u00129 : constant Version_32 := 16#95817ed8#;
   pragma Export (C, u00129, "system__finalization_rootB");
   u00130 : constant Version_32 := 16#5bda189f#;
   pragma Export (C, u00130, "system__finalization_rootS");
   u00131 : constant Version_32 := 16#9881056b#;
   pragma Export (C, u00131, "system__file_control_blockS");
   u00132 : constant Version_32 := 16#47c4dea4#;
   pragma Export (C, u00132, "sky_exampleB");
   u00133 : constant Version_32 := 16#169ae2af#;
   pragma Export (C, u00133, "sky_exampleS");
   u00134 : constant Version_32 := 16#4969a46f#;
   pragma Export (C, u00134, "ada__long_float_text_ioB");
   u00135 : constant Version_32 := 16#0bfe7e10#;
   pragma Export (C, u00135, "ada__long_float_text_ioS");
   u00136 : constant Version_32 := 16#5e511f79#;
   pragma Export (C, u00136, "ada__text_io__generic_auxB");
   u00137 : constant Version_32 := 16#d2ac8a2d#;
   pragma Export (C, u00137, "ada__text_io__generic_auxS");
   u00138 : constant Version_32 := 16#f128bd6e#;
   pragma Export (C, u00138, "system__fat_lfltS");
   u00139 : constant Version_32 := 16#1b1598b6#;
   pragma Export (C, u00139, "system__img_fltS");
   u00140 : constant Version_32 := 16#d71ab463#;
   pragma Export (C, u00140, "system__fat_fltS");
   u00141 : constant Version_32 := 16#1b28662b#;
   pragma Export (C, u00141, "system__float_controlB");
   u00142 : constant Version_32 := 16#f4d42833#;
   pragma Export (C, u00142, "system__float_controlS");
   u00143 : constant Version_32 := 16#1efd3382#;
   pragma Export (C, u00143, "system__img_utilB");
   u00144 : constant Version_32 := 16#6331cfb6#;
   pragma Export (C, u00144, "system__img_utilS");
   u00145 : constant Version_32 := 16#b132d2b7#;
   pragma Export (C, u00145, "system__powten_fltS");
   u00146 : constant Version_32 := 16#c66ce239#;
   pragma Export (C, u00146, "system__img_lfltS");
   u00147 : constant Version_32 := 16#8438771b#;
   pragma Export (C, u00147, "system__img_lluS");
   u00148 : constant Version_32 := 16#b82039c7#;
   pragma Export (C, u00148, "system__powten_lfltS");
   u00149 : constant Version_32 := 16#8dbcc555#;
   pragma Export (C, u00149, "system__img_llfS");
   u00150 : constant Version_32 := 16#8bf81384#;
   pragma Export (C, u00150, "system__fat_llfS");
   u00151 : constant Version_32 := 16#8fb1834c#;
   pragma Export (C, u00151, "system__powten_llfS");
   u00152 : constant Version_32 := 16#c3bdb2c8#;
   pragma Export (C, u00152, "system__val_fltS");
   u00153 : constant Version_32 := 16#b13844f6#;
   pragma Export (C, u00153, "system__exn_fltS");
   u00154 : constant Version_32 := 16#2611fc39#;
   pragma Export (C, u00154, "system__val_lfltS");
   u00155 : constant Version_32 := 16#0f79a52f#;
   pragma Export (C, u00155, "system__exn_lfltS");
   u00156 : constant Version_32 := 16#86c64e74#;
   pragma Export (C, u00156, "system__val_llfS");
   u00157 : constant Version_32 := 16#22d7655f#;
   pragma Export (C, u00157, "system__exn_llfS");
   u00158 : constant Version_32 := 16#3c1a89cd#;
   pragma Export (C, u00158, "ada__numerics__aux_floatS");
   u00159 : constant Version_32 := 16#effcb9fc#;
   pragma Export (C, u00159, "ada__numerics__aux_linker_optionsS");
   u00160 : constant Version_32 := 16#3935e87c#;
   pragma Export (C, u00160, "ada__numerics__aux_long_floatS");
   u00161 : constant Version_32 := 16#8333dc5f#;
   pragma Export (C, u00161, "ada__numerics__aux_long_long_floatS");
   u00162 : constant Version_32 := 16#e2164369#;
   pragma Export (C, u00162, "ada__numerics__aux_short_floatS");
   u00163 : constant Version_32 := 16#edf186ad#;
   pragma Export (C, u00163, "ricemath_skyB");
   u00164 : constant Version_32 := 16#1bf5862c#;
   pragma Export (C, u00164, "ricemath_skyS");
   u00165 : constant Version_32 := 16#e259c480#;
   pragma Export (C, u00165, "system__assertionsB");
   u00166 : constant Version_32 := 16#322b1494#;
   pragma Export (C, u00166, "system__assertionsS");
   u00167 : constant Version_32 := 16#8b2c6428#;
   pragma Export (C, u00167, "ada__assertionsB");
   u00168 : constant Version_32 := 16#cc3ec2fd#;
   pragma Export (C, u00168, "ada__assertionsS");
   u00169 : constant Version_32 := 16#a68c07b6#;
   pragma Export (C, u00169, "ricemath_sky__framesB");
   u00170 : constant Version_32 := 16#d0722282#;
   pragma Export (C, u00170, "ricemath_sky__framesS");
   u00171 : constant Version_32 := 16#8c5518ab#;
   pragma Export (C, u00171, "ricemath_sky__mathB");
   u00172 : constant Version_32 := 16#532a58f2#;
   pragma Export (C, u00172, "ricemath_sky__mathS");
   u00173 : constant Version_32 := 16#60fa5f1a#;
   pragma Export (C, u00173, "ricemath_sky__typesS");
   u00174 : constant Version_32 := 16#13b52fa1#;
   pragma Export (C, u00174, "ricemath_sky__illuminationB");
   u00175 : constant Version_32 := 16#dc0dc164#;
   pragma Export (C, u00175, "ricemath_sky__illuminationS");
   u00176 : constant Version_32 := 16#60b0592e#;
   pragma Export (C, u00176, "ricemath_sky__moonB");
   u00177 : constant Version_32 := 16#9deb5fdf#;
   pragma Export (C, u00177, "ricemath_sky__moonS");
   u00178 : constant Version_32 := 16#803a50ff#;
   pragma Export (C, u00178, "ricemath_sky__parallaxB");
   u00179 : constant Version_32 := 16#4a195e85#;
   pragma Export (C, u00179, "ricemath_sky__parallaxS");
   u00180 : constant Version_32 := 16#b76d178c#;
   pragma Export (C, u00180, "ricemath_sky__timeB");
   u00181 : constant Version_32 := 16#5e37baa7#;
   pragma Export (C, u00181, "ricemath_sky__timeS");
   u00182 : constant Version_32 := 16#1d1cf1eb#;
   pragma Export (C, u00182, "ricemath_sky__phasesB");
   u00183 : constant Version_32 := 16#dad775d5#;
   pragma Export (C, u00183, "ricemath_sky__phasesS");
   u00184 : constant Version_32 := 16#71aa2503#;
   pragma Export (C, u00184, "ricemath_sky__sunB");
   u00185 : constant Version_32 := 16#968d8ff9#;
   pragma Export (C, u00185, "ricemath_sky__sunS");
   u00186 : constant Version_32 := 16#3e4f600b#;
   pragma Export (C, u00186, "ricemath_sky__risesetB");
   u00187 : constant Version_32 := 16#1daf4fd1#;
   pragma Export (C, u00187, "ricemath_sky__risesetS");
   u00188 : constant Version_32 := 16#a5f7b836#;
   pragma Export (C, u00188, "ricemath_sky__sun_eventsB");
   u00189 : constant Version_32 := 16#5ebd506d#;
   pragma Export (C, u00189, "ricemath_sky__sun_eventsS");
   u00190 : constant Version_32 := 16#1b1d7486#;
   pragma Export (C, u00190, "system__memoryB");
   u00191 : constant Version_32 := 16#0cbcf715#;
   pragma Export (C, u00191, "system__memoryS");

   --  BEGIN ELABORATION ORDER
   --  ada%s
   --  ada.characters%s
   --  ada.characters.latin_1%s
   --  interfaces%s
   --  system%s
   --  system.atomic_operations%s
   --  system.float_control%s
   --  system.float_control%b
   --  system.io%s
   --  system.io%b
   --  system.parameters%s
   --  system.parameters%b
   --  system.crtl%s
   --  interfaces.c_streams%s
   --  interfaces.c_streams%b
   --  system.powten_flt%s
   --  system.powten_lflt%s
   --  system.powten_llf%s
   --  system.spark%s
   --  system.spark.cut_operations%s
   --  system.spark.cut_operations%b
   --  system.storage_elements%s
   --  system.stack_checking%s
   --  system.stack_checking%b
   --  system.string_hash%s
   --  system.string_hash%b
   --  system.htable%s
   --  system.htable%b
   --  system.strings%s
   --  system.strings%b
   --  system.traceback_entries%s
   --  system.traceback_entries%b
   --  system.unsigned_types%s
   --  system.wch_con%s
   --  system.wch_con%b
   --  system.wch_jis%s
   --  system.wch_jis%b
   --  system.wch_cnv%s
   --  system.wch_cnv%b
   --  system.exn_flt%s
   --  system.exn_lflt%s
   --  system.exn_llf%s
   --  system.traceback%s
   --  system.traceback%b
   --  ada.characters.handling%s
   --  system.atomic_operations.test_and_set%s
   --  system.case_util%s
   --  system.os_lib%s
   --  system.secondary_stack%s
   --  system.standard_library%s
   --  ada.exceptions%s
   --  system.exceptions_debug%s
   --  system.exceptions_debug%b
   --  system.soft_links%s
   --  system.val_util%s
   --  system.val_util%b
   --  system.val_llu%s
   --  system.val_lli%s
   --  system.wch_stw%s
   --  system.wch_stw%b
   --  ada.exceptions.last_chance_handler%s
   --  ada.exceptions.last_chance_handler%b
   --  ada.exceptions.traceback%s
   --  ada.exceptions.traceback%b
   --  system.address_image%s
   --  system.address_image%b
   --  system.bit_ops%s
   --  system.bit_ops%b
   --  system.bounded_strings%s
   --  system.bounded_strings%b
   --  system.case_util%b
   --  system.exception_table%s
   --  system.exception_table%b
   --  ada.containers%s
   --  ada.io_exceptions%s
   --  ada.numerics%s
   --  ada.numerics.big_numbers%s
   --  ada.strings%s
   --  ada.strings.maps%s
   --  ada.strings.maps%b
   --  ada.strings.maps.constants%s
   --  interfaces.c%s
   --  interfaces.c%b
   --  system.atomic_primitives%s
   --  system.atomic_primitives%b
   --  system.exceptions%s
   --  system.exceptions.machine%s
   --  system.exceptions.machine%b
   --  ada.characters.handling%b
   --  system.atomic_operations.test_and_set%b
   --  system.exception_traces%s
   --  system.exception_traces%b
   --  system.img_int%s
   --  system.img_uns%s
   --  system.memory%s
   --  system.memory%b
   --  system.mmap%s
   --  system.mmap.os_interface%s
   --  system.mmap%b
   --  system.mmap.unix%s
   --  system.mmap.os_interface%b
   --  system.object_reader%s
   --  system.object_reader%b
   --  system.dwarf_lines%s
   --  system.dwarf_lines%b
   --  system.os_lib%b
   --  system.secondary_stack%b
   --  system.soft_links.initialize%s
   --  system.soft_links.initialize%b
   --  system.soft_links%b
   --  system.standard_library%b
   --  system.traceback.symbolic%s
   --  system.traceback.symbolic%b
   --  ada.exceptions%b
   --  ada.assertions%s
   --  ada.assertions%b
   --  ada.numerics.aux_linker_options%s
   --  ada.numerics.aux_float%s
   --  ada.numerics.aux_long_float%s
   --  ada.numerics.aux_long_long_float%s
   --  ada.numerics.aux_short_float%s
   --  ada.strings.utf_encoding%s
   --  ada.strings.utf_encoding%b
   --  ada.strings.utf_encoding.strings%s
   --  ada.strings.utf_encoding.strings%b
   --  ada.strings.utf_encoding.wide_strings%s
   --  ada.strings.utf_encoding.wide_strings%b
   --  ada.strings.utf_encoding.wide_wide_strings%s
   --  ada.strings.utf_encoding.wide_wide_strings%b
   --  ada.tags%s
   --  ada.tags%b
   --  ada.strings.text_buffers%s
   --  ada.strings.text_buffers%b
   --  ada.strings.text_buffers.utils%s
   --  ada.strings.text_buffers.utils%b
   --  system.fat_flt%s
   --  system.fat_lflt%s
   --  system.fat_llf%s
   --  system.put_images%s
   --  system.put_images%b
   --  ada.streams%s
   --  ada.streams%b
   --  system.file_control_block%s
   --  system.finalization_root%s
   --  system.finalization_root%b
   --  ada.finalization%s
   --  system.file_io%s
   --  system.file_io%b
   --  system.val_flt%s
   --  system.val_lflt%s
   --  system.val_llf%s
   --  ada.text_io%s
   --  ada.text_io%b
   --  ada.text_io.generic_aux%s
   --  ada.text_io.generic_aux%b
   --  system.assertions%s
   --  system.assertions%b
   --  system.img_llu%s
   --  system.img_util%s
   --  system.img_util%b
   --  system.img_flt%s
   --  system.img_lflt%s
   --  system.img_llf%s
   --  ada.long_float_text_io%s
   --  ada.long_float_text_io%b
   --  ricemath_sky%s
   --  ricemath_sky%b
   --  ricemath_sky.math%s
   --  ricemath_sky.math%b
   --  ricemath_sky.types%s
   --  ricemath_sky.frames%s
   --  ricemath_sky.frames%b
   --  ricemath_sky.illumination%s
   --  ricemath_sky.illumination%b
   --  ricemath_sky.parallax%s
   --  ricemath_sky.parallax%b
   --  ricemath_sky.riseset%s
   --  ricemath_sky.riseset%b
   --  ricemath_sky.time%s
   --  ricemath_sky.time%b
   --  ricemath_sky.moon%s
   --  ricemath_sky.moon%b
   --  ricemath_sky.sun%s
   --  ricemath_sky.sun%b
   --  ricemath_sky.phases%s
   --  ricemath_sky.phases%b
   --  ricemath_sky.sun_events%s
   --  ricemath_sky.sun_events%b
   --  sky_example%s
   --  sky_example%b
   --  sky_example_main%b
   --  END ELABORATION ORDER

end ada_main;
