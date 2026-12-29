# The rust library dynamically links the Steam API, which cargokit does not know
# about. steamworks-sys places the redistributable in its cargo OUT_DIR, whose
# path contains a hash, so it can only be located after cargo has run.
#
# Included from a CMakeLists.txt this provides bundle_steam_api(); run as a
# script (cmake -P) it does the actual copying.

if(CMAKE_SCRIPT_MODE_FILE STREQUAL CMAKE_CURRENT_LIST_FILE)
  # Matches both build/steamworks-sys-<hash>/out and build/steamworks-sys/<hash>/out,
  # depending on the cargo version.
  if(CONFIG STREQUAL "Debug")
    set(PROFILE "debug")
  else()
    set(PROFILE "release")
  endif()
  file(GLOB_RECURSE candidates "${CARGO_DIR}/*/${PROFILE}/build/steamworks-sys*/${LIB_NAME}")
  if(NOT candidates)
    message(FATAL_ERROR "${LIB_NAME} not found in ${CARGO_DIR}")
  endif()

  # Outputs of older steamworks-sys versions may still be around, use the newest.
  list(GET candidates 0 newest)
  foreach(candidate IN LISTS candidates)
    if("${candidate}" IS_NEWER_THAN "${newest}")
      set(newest "${candidate}")
    endif()
  endforeach()

  file(COPY "${newest}" DESTINATION "${OUTPUT_DIR}")
  return()
endif()

set(STEAM_API_SCRIPT "${CMAKE_CURRENT_LIST_FILE}")

# Copies the Steam API library next to the library built by apply_cargokit(target)
# and stores its path in out_var.
function(bundle_steam_api target out_var)
  if(WIN32)
    set(lib_name "steam_api64.dll")
  else()
    set(lib_name "libsteam_api.so")
  endif()

  if(CMAKE_CONFIGURATION_TYPES)
    set(output_dir "${CMAKE_CURRENT_BINARY_DIR}/$<CONFIG>")
  else()
    set(output_dir "${CMAKE_CURRENT_BINARY_DIR}")
  endif()

  add_custom_target("${target}_steam_api" ALL
    COMMAND ${CMAKE_COMMAND}
      "-DCARGO_DIR=${CMAKE_CURRENT_BINARY_DIR}/cargokit_build"
      "-DCONFIG=$<CONFIG>"
      "-DLIB_NAME=${lib_name}"
      "-DOUTPUT_DIR=${output_dir}"
      -P "${STEAM_API_SCRIPT}"
    VERBATIM
  )
  add_dependencies("${target}_steam_api" "${target}_cargokit")

  set("${out_var}" "${output_dir}/${lib_name}" PARENT_SCOPE)
endfunction()
