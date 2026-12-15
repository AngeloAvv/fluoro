import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';

part 'customization_mapper.g.dart';

@Mapper()
abstract class CustomizationMapper {
  const CustomizationMapper();

  Customization from(CustomizationDTO dto);

  CustomizationDTO toDTO(Customization customization);
}
