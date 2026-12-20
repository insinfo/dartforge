import 'package:ngx_next/core.dart';

@Injectable(providedIn: null)
class Far {
  Far(Near near);
}

@Injectable(providedIn: null)
class Near {}

@Injectable(providedIn: 'platform')
class Elsewhere {}

const moreServices = [Near, Elsewhere];
const allServices = [Far, ...moreServices];
