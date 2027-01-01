// Functions of thousands of instructions: in production the compiler cuts them into
// parts. The order, the exceptions, the variables and the collector see no difference.
import 'dart:async';

var log = 0;
var bad = -1;

int f(int k) {
  log = (log * 31 + k) & 0xffffff;
  if (k == bad) throw StateError('at $k');
  return k;
}

class Box {
  final int v;
  final List<int> data;
  Box(this.v) : data = List.filled(v % 7, v);
  @override
  String toString() => 'Box($v, ${data.length})';
}

/// The first, the last and a sum of what the elements write.
String short(Iterable<Object?> all) =>
    '${all.length} ${all.first} ${all.last} ${all.fold<int>(0, (a, e) => (a * 7 + '$e'.length) & 0xffff)}';

List<int> calls() => [
    f(0), f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), f(9), f(10), f(11), f(12), f(13), f(14), f(15),
    f(16), f(17), f(18), f(19), f(20), f(21), f(22), f(23), f(24), f(25), f(26), f(27), f(28), f(29), f(30), f(31),
    f(32), f(33), f(34), f(35), f(36), f(37), f(38), f(39), f(40), f(41), f(42), f(43), f(44), f(45), f(46), f(47),
    f(48), f(49), f(50), f(51), f(52), f(53), f(54), f(55), f(56), f(57), f(58), f(59), f(60), f(61), f(62), f(63),
    f(64), f(65), f(66), f(67), f(68), f(69), f(70), f(71), f(72), f(73), f(74), f(75), f(76), f(77), f(78), f(79),
    f(80), f(81), f(82), f(83), f(84), f(85), f(86), f(87), f(88), f(89), f(90), f(91), f(92), f(93), f(94), f(95),
    f(96), f(97), f(98), f(99), f(100), f(101), f(102), f(103), f(104), f(105), f(106), f(107), f(108), f(109), f(110), f(111),
    f(112), f(113), f(114), f(115), f(116), f(117), f(118), f(119), f(120), f(121), f(122), f(123), f(124), f(125), f(126), f(127),
    f(128), f(129), f(130), f(131), f(132), f(133), f(134), f(135), f(136), f(137), f(138), f(139), f(140), f(141), f(142), f(143),
    f(144), f(145), f(146), f(147), f(148), f(149), f(150), f(151), f(152), f(153), f(154), f(155), f(156), f(157), f(158), f(159),
    f(160), f(161), f(162), f(163), f(164), f(165), f(166), f(167), f(168), f(169), f(170), f(171), f(172), f(173), f(174), f(175),
    f(176), f(177), f(178), f(179), f(180), f(181), f(182), f(183), f(184), f(185), f(186), f(187), f(188), f(189), f(190), f(191),
    f(192), f(193), f(194), f(195), f(196), f(197), f(198), f(199), f(200), f(201), f(202), f(203), f(204), f(205), f(206), f(207),
    f(208), f(209), f(210), f(211), f(212), f(213), f(214), f(215), f(216), f(217), f(218), f(219), f(220), f(221), f(222), f(223),
    f(224), f(225), f(226), f(227), f(228), f(229), f(230), f(231), f(232), f(233), f(234), f(235), f(236), f(237), f(238), f(239),
    f(240), f(241), f(242), f(243), f(244), f(245), f(246), f(247), f(248), f(249), f(250), f(251), f(252), f(253), f(254), f(255),
    f(256), f(257), f(258), f(259), f(260), f(261), f(262), f(263), f(264), f(265), f(266), f(267), f(268), f(269), f(270), f(271),
    f(272), f(273), f(274), f(275), f(276), f(277), f(278), f(279), f(280), f(281), f(282), f(283), f(284), f(285), f(286), f(287),
    f(288), f(289), f(290), f(291), f(292), f(293), f(294), f(295), f(296), f(297), f(298), f(299), f(300), f(301), f(302), f(303),
    f(304), f(305), f(306), f(307), f(308), f(309), f(310), f(311), f(312), f(313), f(314), f(315), f(316), f(317), f(318), f(319),
    f(320), f(321), f(322), f(323), f(324), f(325), f(326), f(327), f(328), f(329), f(330), f(331), f(332), f(333), f(334), f(335),
    f(336), f(337), f(338), f(339), f(340), f(341), f(342), f(343), f(344), f(345), f(346), f(347), f(348), f(349), f(350), f(351),
    f(352), f(353), f(354), f(355), f(356), f(357), f(358), f(359), f(360), f(361), f(362), f(363), f(364), f(365), f(366), f(367),
    f(368), f(369), f(370), f(371), f(372), f(373), f(374), f(375), f(376), f(377), f(378), f(379), f(380), f(381), f(382), f(383),
    f(384), f(385), f(386), f(387), f(388), f(389), f(390), f(391), f(392), f(393), f(394), f(395), f(396), f(397), f(398), f(399),
    f(400), f(401), f(402), f(403), f(404), f(405), f(406), f(407), f(408), f(409), f(410), f(411), f(412), f(413), f(414), f(415),
    f(416), f(417), f(418), f(419), f(420), f(421), f(422), f(423), f(424), f(425), f(426), f(427), f(428), f(429), f(430), f(431),
    f(432), f(433), f(434), f(435), f(436), f(437), f(438), f(439), f(440), f(441), f(442), f(443), f(444), f(445), f(446), f(447),
    f(448), f(449), f(450), f(451), f(452), f(453), f(454), f(455), f(456), f(457), f(458), f(459), f(460), f(461), f(462), f(463),
    f(464), f(465), f(466), f(467), f(468), f(469), f(470), f(471), f(472), f(473), f(474), f(475), f(476), f(477), f(478), f(479),
    f(480), f(481), f(482), f(483), f(484), f(485), f(486), f(487), f(488), f(489), f(490), f(491), f(492), f(493), f(494), f(495),
    f(496), f(497), f(498), f(499), f(500), f(501), f(502), f(503), f(504), f(505), f(506), f(507), f(508), f(509), f(510), f(511),
    f(512), f(513), f(514), f(515), f(516), f(517), f(518), f(519), f(520), f(521), f(522), f(523), f(524), f(525), f(526), f(527),
    f(528), f(529), f(530), f(531), f(532), f(533), f(534), f(535), f(536), f(537), f(538), f(539), f(540), f(541), f(542), f(543),
    f(544), f(545), f(546), f(547), f(548), f(549), f(550), f(551), f(552), f(553), f(554), f(555), f(556), f(557), f(558), f(559),
    f(560), f(561), f(562), f(563), f(564), f(565), f(566), f(567), f(568), f(569), f(570), f(571), f(572), f(573), f(574), f(575),
    f(576), f(577), f(578), f(579), f(580), f(581), f(582), f(583), f(584), f(585), f(586), f(587), f(588), f(589), f(590), f(591),
    f(592), f(593), f(594), f(595), f(596), f(597), f(598), f(599), f(600), f(601), f(602), f(603), f(604), f(605), f(606), f(607),
    f(608), f(609), f(610), f(611), f(612), f(613), f(614), f(615), f(616), f(617), f(618), f(619), f(620), f(621), f(622), f(623),
    f(624), f(625), f(626), f(627), f(628), f(629), f(630), f(631), f(632), f(633), f(634), f(635), f(636), f(637), f(638), f(639),
    f(640), f(641), f(642), f(643), f(644), f(645), f(646), f(647), f(648), f(649), f(650), f(651), f(652), f(653), f(654), f(655),
    f(656), f(657), f(658), f(659), f(660), f(661), f(662), f(663), f(664), f(665), f(666), f(667), f(668), f(669), f(670), f(671),
    f(672), f(673), f(674), f(675), f(676), f(677), f(678), f(679), f(680), f(681), f(682), f(683), f(684), f(685), f(686), f(687),
    f(688), f(689), f(690), f(691), f(692), f(693), f(694), f(695), f(696), f(697), f(698), f(699),
    ];

/// The handler reads what the function had before the literal, and what it writes.
String handled() {
  var before = 'none';
  var count = 0;
  int next(int k) {
    count++;
    return f(k);
  }

  try {
    before = 'start';
    final list = [
      next(0), next(1), next(2), next(3), next(4), next(5), next(6), next(7), next(8), next(9), next(10), next(11), next(12), next(13), next(14), next(15),
      next(16), next(17), next(18), next(19), next(20), next(21), next(22), next(23), next(24), next(25), next(26), next(27), next(28), next(29), next(30), next(31),
      next(32), next(33), next(34), next(35), next(36), next(37), next(38), next(39), next(40), next(41), next(42), next(43), next(44), next(45), next(46), next(47),
      next(48), next(49), next(50), next(51), next(52), next(53), next(54), next(55), next(56), next(57), next(58), next(59), next(60), next(61), next(62), next(63),
      next(64), next(65), next(66), next(67), next(68), next(69), next(70), next(71), next(72), next(73), next(74), next(75), next(76), next(77), next(78), next(79),
      next(80), next(81), next(82), next(83), next(84), next(85), next(86), next(87), next(88), next(89), next(90), next(91), next(92), next(93), next(94), next(95),
      next(96), next(97), next(98), next(99), next(100), next(101), next(102), next(103), next(104), next(105), next(106), next(107), next(108), next(109), next(110), next(111),
      next(112), next(113), next(114), next(115), next(116), next(117), next(118), next(119), next(120), next(121), next(122), next(123), next(124), next(125), next(126), next(127),
      next(128), next(129), next(130), next(131), next(132), next(133), next(134), next(135), next(136), next(137), next(138), next(139), next(140), next(141), next(142), next(143),
      next(144), next(145), next(146), next(147), next(148), next(149), next(150), next(151), next(152), next(153), next(154), next(155), next(156), next(157), next(158), next(159),
      next(160), next(161), next(162), next(163), next(164), next(165), next(166), next(167), next(168), next(169), next(170), next(171), next(172), next(173), next(174), next(175),
      next(176), next(177), next(178), next(179), next(180), next(181), next(182), next(183), next(184), next(185), next(186), next(187), next(188), next(189), next(190), next(191),
      next(192), next(193), next(194), next(195), next(196), next(197), next(198), next(199), next(200), next(201), next(202), next(203), next(204), next(205), next(206), next(207),
      next(208), next(209), next(210), next(211), next(212), next(213), next(214), next(215), next(216), next(217), next(218), next(219), next(220), next(221), next(222), next(223),
      next(224), next(225), next(226), next(227), next(228), next(229), next(230), next(231), next(232), next(233), next(234), next(235), next(236), next(237), next(238), next(239),
      next(240), next(241), next(242), next(243), next(244), next(245), next(246), next(247), next(248), next(249), next(250), next(251), next(252), next(253), next(254), next(255),
      next(256), next(257), next(258), next(259), next(260), next(261), next(262), next(263), next(264), next(265), next(266), next(267), next(268), next(269), next(270), next(271),
      next(272), next(273), next(274), next(275), next(276), next(277), next(278), next(279), next(280), next(281), next(282), next(283), next(284), next(285), next(286), next(287),
      next(288), next(289), next(290), next(291), next(292), next(293), next(294), next(295), next(296), next(297), next(298), next(299), next(300), next(301), next(302), next(303),
      next(304), next(305), next(306), next(307), next(308), next(309), next(310), next(311), next(312), next(313), next(314), next(315), next(316), next(317), next(318), next(319),
      next(320), next(321), next(322), next(323), next(324), next(325), next(326), next(327), next(328), next(329), next(330), next(331), next(332), next(333), next(334), next(335),
      next(336), next(337), next(338), next(339), next(340), next(341), next(342), next(343), next(344), next(345), next(346), next(347), next(348), next(349), next(350), next(351),
      next(352), next(353), next(354), next(355), next(356), next(357), next(358), next(359), next(360), next(361), next(362), next(363), next(364), next(365), next(366), next(367),
      next(368), next(369), next(370), next(371), next(372), next(373), next(374), next(375), next(376), next(377), next(378), next(379), next(380), next(381), next(382), next(383),
      next(384), next(385), next(386), next(387), next(388), next(389), next(390), next(391), next(392), next(393), next(394), next(395), next(396), next(397), next(398), next(399),
      next(400), next(401), next(402), next(403), next(404), next(405), next(406), next(407), next(408), next(409), next(410), next(411), next(412), next(413), next(414), next(415),
      next(416), next(417), next(418), next(419), next(420), next(421), next(422), next(423), next(424), next(425), next(426), next(427), next(428), next(429), next(430), next(431),
      next(432), next(433), next(434), next(435), next(436), next(437), next(438), next(439), next(440), next(441), next(442), next(443), next(444), next(445), next(446), next(447),
      next(448), next(449), next(450), next(451), next(452), next(453), next(454), next(455), next(456), next(457), next(458), next(459), next(460), next(461), next(462), next(463),
      next(464), next(465), next(466), next(467), next(468), next(469), next(470), next(471), next(472), next(473), next(474), next(475), next(476), next(477), next(478), next(479),
      next(480), next(481), next(482), next(483), next(484), next(485), next(486), next(487), next(488), next(489), next(490), next(491), next(492), next(493), next(494), next(495),
      next(496), next(497), next(498), next(499), next(500), next(501), next(502), next(503), next(504), next(505), next(506), next(507), next(508), next(509), next(510), next(511),
      next(512), next(513), next(514), next(515), next(516), next(517), next(518), next(519), next(520), next(521), next(522), next(523), next(524), next(525), next(526), next(527),
      next(528), next(529), next(530), next(531), next(532), next(533), next(534), next(535), next(536), next(537), next(538), next(539), next(540), next(541), next(542), next(543),
      next(544), next(545), next(546), next(547), next(548), next(549), next(550), next(551), next(552), next(553), next(554), next(555), next(556), next(557), next(558), next(559),
      next(560), next(561), next(562), next(563), next(564), next(565), next(566), next(567), next(568), next(569), next(570), next(571), next(572), next(573), next(574), next(575),
      next(576), next(577), next(578), next(579), next(580), next(581), next(582), next(583), next(584), next(585), next(586), next(587), next(588), next(589), next(590), next(591),
      next(592), next(593), next(594), next(595), next(596), next(597), next(598), next(599), next(600), next(601), next(602), next(603), next(604), next(605), next(606), next(607),
      next(608), next(609), next(610), next(611), next(612), next(613), next(614), next(615), next(616), next(617), next(618), next(619), next(620), next(621), next(622), next(623),
      next(624), next(625), next(626), next(627), next(628), next(629), next(630), next(631), next(632), next(633), next(634), next(635), next(636), next(637), next(638), next(639),
      next(640), next(641), next(642), next(643), next(644), next(645), next(646), next(647), next(648), next(649), next(650), next(651), next(652), next(653), next(654), next(655),
      next(656), next(657), next(658), next(659), next(660), next(661), next(662), next(663), next(664), next(665), next(666), next(667), next(668), next(669), next(670), next(671),
      next(672), next(673), next(674), next(675), next(676), next(677), next(678), next(679), next(680), next(681), next(682), next(683), next(684), next(685), next(686), next(687),
      next(688), next(689), next(690), next(691), next(692), next(693), next(694), next(695), next(696), next(697), next(698), next(699),
    ];
    before = 'done ${list.length}';
  } on StateError catch (e) {
    return '$before $count $e';
  } finally {
    count += 1000;
  }
  return '$before $count';
}

/// Elements that write a variable that others read, also through a closure.
List<Object?> written(int n) {
  final read = () => n;
  return [
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5,
    '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null,
    read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++,
    read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2,
    n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n',
    null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
    n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40, n++, read(),
    n += 2, n * 1.5, '$n', null, read() > 40, n++, read(), n += 2, n * 1.5, '$n', null, read() > 40,
  ];
}

/// Objects made one after the other, all alive until the end.
List<Box> objects(int k) => [
    Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11),
    Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23),
    Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35),
    Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47),
    Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9),
    Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21),
    Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33),
    Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45),
    Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7),
    Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19),
    Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31),
    Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43),
    Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5),
    Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17),
    Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29),
    Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41),
    Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3),
    Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15),
    Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27),
    Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39),
    Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1),
    Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13),
    Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25),
    Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37),
    Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49),
    Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11),
    Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23),
    Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35),
    Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47),
    Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9),
    Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21),
    Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33),
    Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45),
    Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7),
    Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19),
    Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31),
    Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43),
    Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5),
    Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17),
    Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29),
    Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41),
    Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3),
    Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15),
    Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27),
    Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39),
    Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1),
    Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13),
    Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25),
    Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37),
    Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49),
    Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9), Box(k + 10), Box(k + 11),
    Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21), Box(k + 22), Box(k + 23),
    Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33), Box(k + 34), Box(k + 35),
    Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45), Box(k + 46), Box(k + 47),
    Box(k + 48), Box(k + 49), Box(k + 0), Box(k + 1), Box(k + 2), Box(k + 3), Box(k + 4), Box(k + 5), Box(k + 6), Box(k + 7), Box(k + 8), Box(k + 9),
    Box(k + 10), Box(k + 11), Box(k + 12), Box(k + 13), Box(k + 14), Box(k + 15), Box(k + 16), Box(k + 17), Box(k + 18), Box(k + 19), Box(k + 20), Box(k + 21),
    Box(k + 22), Box(k + 23), Box(k + 24), Box(k + 25), Box(k + 26), Box(k + 27), Box(k + 28), Box(k + 29), Box(k + 30), Box(k + 31), Box(k + 32), Box(k + 33),
    Box(k + 34), Box(k + 35), Box(k + 36), Box(k + 37), Box(k + 38), Box(k + 39), Box(k + 40), Box(k + 41), Box(k + 42), Box(k + 43), Box(k + 44), Box(k + 45),
    Box(k + 46), Box(k + 47), Box(k + 48), Box(k + 49),
    ];

class Counter<T> {
  int total = 0;
  T add(T x) {
    total++;
    return x;
  }

  Set<Object?> all(T x, T y) => {
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x],
        this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
        add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x),
        total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total,
        add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y),
        <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000, add(x), total, add(y), <T>[x], this.total + 5000,
      };
}

/// Repeated keys: the last value stays, in the place of the first.
Map<int, String> map(int d) => {
    f(0): '${f(0)}', f(7): '${f(1)}', f(14): '${f(2)}', f(21): '${f(3)}', f(28): '${f(4)}', f(35): '${f(5)}',
    f(42): '${f(6)}', f(49): '${f(7)}', f(56): '${f(8)}', f(63): '${f(9)}', f(70): '${f(10)}', f(77): '${f(11)}',
    f(84): '${f(12)}', f(91): '${f(13)}', f(98): '${f(14)}', f(105): '${f(15)}', f(112): '${f(16)}', f(119): '${f(17)}',
    f(126): '${f(18)}', f(133): '${f(19)}', f(140): '${f(20)}', f(147): '${f(21)}', f(154): '${f(22)}', f(161): '${f(23)}',
    f(168): '${f(24)}', f(175): '${f(25)}', f(182): '${f(26)}', f(189): '${f(27)}', f(196): '${f(28)}', f(203): '${f(29)}',
    f(210): '${f(30)}', f(217): '${f(31)}', f(224): '${f(32)}', f(231): '${f(33)}', f(238): '${f(34)}', f(245): '${f(35)}',
    f(252): '${f(36)}', f(259): '${f(37)}', f(266): '${f(38)}', f(273): '${f(39)}', f(280): '${f(40)}', f(287): '${f(41)}',
    f(294): '${f(42)}', f(301): '${f(43)}', f(308): '${f(44)}', f(315): '${f(45)}', f(322): '${f(46)}', f(329): '${f(47)}',
    f(336): '${f(48)}', f(343): '${f(49)}', f(350): '${f(50)}', f(357): '${f(51)}', f(364): '${f(52)}', f(371): '${f(53)}',
    f(378): '${f(54)}', f(385): '${f(55)}', f(392): '${f(56)}', f(399): '${f(57)}', f(406): '${f(58)}', f(413): '${f(59)}',
    f(420): '${f(60)}', f(427): '${f(61)}', f(434): '${f(62)}', f(441): '${f(63)}', f(448): '${f(64)}', f(455): '${f(65)}',
    f(462): '${f(66)}', f(469): '${f(67)}', f(476): '${f(68)}', f(483): '${f(69)}', f(490): '${f(70)}', f(497): '${f(71)}',
    f(4): '${f(72)}', f(11): '${f(73)}', f(18): '${f(74)}', f(25): '${f(75)}', f(32): '${f(76)}', f(39): '${f(77)}',
    f(46): '${f(78)}', f(53): '${f(79)}', f(60): '${f(80)}', f(67): '${f(81)}', f(74): '${f(82)}', f(81): '${f(83)}',
    f(88): '${f(84)}', f(95): '${f(85)}', f(102): '${f(86)}', f(109): '${f(87)}', f(116): '${f(88)}', f(123): '${f(89)}',
    f(130): '${f(90)}', f(137): '${f(91)}', f(144): '${f(92)}', f(151): '${f(93)}', f(158): '${f(94)}', f(165): '${f(95)}',
    f(172): '${f(96)}', f(179): '${f(97)}', f(186): '${f(98)}', f(193): '${f(99)}', f(200): '${f(100)}', f(207): '${f(101)}',
    f(214): '${f(102)}', f(221): '${f(103)}', f(228): '${f(104)}', f(235): '${f(105)}', f(242): '${f(106)}', f(249): '${f(107)}',
    f(256): '${f(108)}', f(263): '${f(109)}', f(270): '${f(110)}', f(277): '${f(111)}', f(284): '${f(112)}', f(291): '${f(113)}',
    f(298): '${f(114)}', f(305): '${f(115)}', f(312): '${f(116)}', f(319): '${f(117)}', f(326): '${f(118)}', f(333): '${f(119)}',
    f(340): '${f(120)}', f(347): '${f(121)}', f(354): '${f(122)}', f(361): '${f(123)}', f(368): '${f(124)}', f(375): '${f(125)}',
    f(382): '${f(126)}', f(389): '${f(127)}', f(396): '${f(128)}', f(403): '${f(129)}', f(410): '${f(130)}', f(417): '${f(131)}',
    f(424): '${f(132)}', f(431): '${f(133)}', f(438): '${f(134)}', f(445): '${f(135)}', f(452): '${f(136)}', f(459): '${f(137)}',
    f(466): '${f(138)}', f(473): '${f(139)}', f(480): '${f(140)}', f(487): '${f(141)}', f(494): '${f(142)}', f(1): '${f(143)}',
    f(8): '${f(144)}', f(15): '${f(145)}', f(22): '${f(146)}', f(29): '${f(147)}', f(36): '${f(148)}', f(43): '${f(149)}',
    f(50): '${f(150)}', f(57): '${f(151)}', f(64): '${f(152)}', f(71): '${f(153)}', f(78): '${f(154)}', f(85): '${f(155)}',
    f(92): '${f(156)}', f(99): '${f(157)}', f(106): '${f(158)}', f(113): '${f(159)}', f(120): '${f(160)}', f(127): '${f(161)}',
    f(134): '${f(162)}', f(141): '${f(163)}', f(148): '${f(164)}', f(155): '${f(165)}', f(162): '${f(166)}', f(169): '${f(167)}',
    f(176): '${f(168)}', f(183): '${f(169)}', f(190): '${f(170)}', f(197): '${f(171)}', f(204): '${f(172)}', f(211): '${f(173)}',
    f(218): '${f(174)}', f(225): '${f(175)}', f(232): '${f(176)}', f(239): '${f(177)}', f(246): '${f(178)}', f(253): '${f(179)}',
    f(260): '${f(180)}', f(267): '${f(181)}', f(274): '${f(182)}', f(281): '${f(183)}', f(288): '${f(184)}', f(295): '${f(185)}',
    f(302): '${f(186)}', f(309): '${f(187)}', f(316): '${f(188)}', f(323): '${f(189)}', f(330): '${f(190)}', f(337): '${f(191)}',
    f(344): '${f(192)}', f(351): '${f(193)}', f(358): '${f(194)}', f(365): '${f(195)}', f(372): '${f(196)}', f(379): '${f(197)}',
    f(386): '${f(198)}', f(393): '${f(199)}', f(400): '${f(200)}', f(407): '${f(201)}', f(414): '${f(202)}', f(421): '${f(203)}',
    f(428): '${f(204)}', f(435): '${f(205)}', f(442): '${f(206)}', f(449): '${f(207)}', f(456): '${f(208)}', f(463): '${f(209)}',
    f(470): '${f(210)}', f(477): '${f(211)}', f(484): '${f(212)}', f(491): '${f(213)}', f(498): '${f(214)}', f(5): '${f(215)}',
    f(12): '${f(216)}', f(19): '${f(217)}', f(26): '${f(218)}', f(33): '${f(219)}', f(40): '${f(220)}', f(47): '${f(221)}',
    f(54): '${f(222)}', f(61): '${f(223)}', f(68): '${f(224)}', f(75): '${f(225)}', f(82): '${f(226)}', f(89): '${f(227)}',
    f(96): '${f(228)}', f(103): '${f(229)}', f(110): '${f(230)}', f(117): '${f(231)}', f(124): '${f(232)}', f(131): '${f(233)}',
    f(138): '${f(234)}', f(145): '${f(235)}', f(152): '${f(236)}', f(159): '${f(237)}', f(166): '${f(238)}', f(173): '${f(239)}',
    f(180): '${f(240)}', f(187): '${f(241)}', f(194): '${f(242)}', f(201): '${f(243)}', f(208): '${f(244)}', f(215): '${f(245)}',
    f(222): '${f(246)}', f(229): '${f(247)}', f(236): '${f(248)}', f(243): '${f(249)}', f(250): '${f(250)}', f(257): '${f(251)}',
    f(264): '${f(252)}', f(271): '${f(253)}', f(278): '${f(254)}', f(285): '${f(255)}', f(292): '${f(256)}', f(299): '${f(257)}',
    f(306): '${f(258)}', f(313): '${f(259)}', f(320): '${f(260)}', f(327): '${f(261)}', f(334): '${f(262)}', f(341): '${f(263)}',
    f(348): '${f(264)}', f(355): '${f(265)}', f(362): '${f(266)}', f(369): '${f(267)}', f(376): '${f(268)}', f(383): '${f(269)}',
    f(390): '${f(270)}', f(397): '${f(271)}', f(404): '${f(272)}', f(411): '${f(273)}', f(418): '${f(274)}', f(425): '${f(275)}',
    f(432): '${f(276)}', f(439): '${f(277)}', f(446): '${f(278)}', f(453): '${f(279)}', f(460): '${f(280)}', f(467): '${f(281)}',
    f(474): '${f(282)}', f(481): '${f(283)}', f(488): '${f(284)}', f(495): '${f(285)}', f(2): '${f(286)}', f(9): '${f(287)}',
    f(16): '${f(288)}', f(23): '${f(289)}', f(30): '${f(290)}', f(37): '${f(291)}', f(44): '${f(292)}', f(51): '${f(293)}',
    f(58): '${f(294)}', f(65): '${f(295)}', f(72): '${f(296)}', f(79): '${f(297)}', f(86): '${f(298)}', f(93): '${f(299)}',
    f(100): '${f(300)}', f(107): '${f(301)}', f(114): '${f(302)}', f(121): '${f(303)}', f(128): '${f(304)}', f(135): '${f(305)}',
    f(142): '${f(306)}', f(149): '${f(307)}', f(156): '${f(308)}', f(163): '${f(309)}', f(170): '${f(310)}', f(177): '${f(311)}',
    f(184): '${f(312)}', f(191): '${f(313)}', f(198): '${f(314)}', f(205): '${f(315)}', f(212): '${f(316)}', f(219): '${f(317)}',
    f(226): '${f(318)}', f(233): '${f(319)}', f(240): '${f(320)}', f(247): '${f(321)}', f(254): '${f(322)}', f(261): '${f(323)}',
    f(268): '${f(324)}', f(275): '${f(325)}', f(282): '${f(326)}', f(289): '${f(327)}', f(296): '${f(328)}', f(303): '${f(329)}',
    f(310): '${f(330)}', f(317): '${f(331)}', f(324): '${f(332)}', f(331): '${f(333)}', f(338): '${f(334)}', f(345): '${f(335)}',
    f(352): '${f(336)}', f(359): '${f(337)}', f(366): '${f(338)}', f(373): '${f(339)}', f(380): '${f(340)}', f(387): '${f(341)}',
    f(394): '${f(342)}', f(401): '${f(343)}', f(408): '${f(344)}', f(415): '${f(345)}', f(422): '${f(346)}', f(429): '${f(347)}',
    f(436): '${f(348)}', f(443): '${f(349)}', f(450): '${f(350)}', f(457): '${f(351)}', f(464): '${f(352)}', f(471): '${f(353)}',
    f(478): '${f(354)}', f(485): '${f(355)}', f(492): '${f(356)}', f(499): '${f(357)}', f(6): '${f(358)}', f(13): '${f(359)}',
    f(20): '${f(360)}', f(27): '${f(361)}', f(34): '${f(362)}', f(41): '${f(363)}', f(48): '${f(364)}', f(55): '${f(365)}',
    f(62): '${f(366)}', f(69): '${f(367)}', f(76): '${f(368)}', f(83): '${f(369)}', f(90): '${f(370)}', f(97): '${f(371)}',
    f(104): '${f(372)}', f(111): '${f(373)}', f(118): '${f(374)}', f(125): '${f(375)}', f(132): '${f(376)}', f(139): '${f(377)}',
    f(146): '${f(378)}', f(153): '${f(379)}', f(160): '${f(380)}', f(167): '${f(381)}', f(174): '${f(382)}', f(181): '${f(383)}',
    f(188): '${f(384)}', f(195): '${f(385)}', f(202): '${f(386)}', f(209): '${f(387)}', f(216): '${f(388)}', f(223): '${f(389)}',
    f(230): '${f(390)}', f(237): '${f(391)}', f(244): '${f(392)}', f(251): '${f(393)}', f(258): '${f(394)}', f(265): '${f(395)}',
    f(272): '${f(396)}', f(279): '${f(397)}', f(286): '${f(398)}', f(293): '${f(399)}', f(300): '${f(400)}', f(307): '${f(401)}',
    f(314): '${f(402)}', f(321): '${f(403)}', f(328): '${f(404)}', f(335): '${f(405)}', f(342): '${f(406)}', f(349): '${f(407)}',
    f(356): '${f(408)}', f(363): '${f(409)}', f(370): '${f(410)}', f(377): '${f(411)}', f(384): '${f(412)}', f(391): '${f(413)}',
    f(398): '${f(414)}', f(405): '${f(415)}', f(412): '${f(416)}', f(419): '${f(417)}', f(426): '${f(418)}', f(433): '${f(419)}',
    f(440): '${f(420)}', f(447): '${f(421)}', f(454): '${f(422)}', f(461): '${f(423)}', f(468): '${f(424)}', f(475): '${f(425)}',
    f(482): '${f(426)}', f(489): '${f(427)}', f(496): '${f(428)}', f(3): '${f(429)}', f(10): '${f(430)}', f(17): '${f(431)}',
    f(24): '${f(432)}', f(31): '${f(433)}', f(38): '${f(434)}', f(45): '${f(435)}', f(52): '${f(436)}', f(59): '${f(437)}',
    f(66): '${f(438)}', f(73): '${f(439)}', f(80): '${f(440)}', f(87): '${f(441)}', f(94): '${f(442)}', f(101): '${f(443)}',
    f(108): '${f(444)}', f(115): '${f(445)}', f(122): '${f(446)}', f(129): '${f(447)}', f(136): '${f(448)}', f(143): '${f(449)}',
    f(150): '${f(450)}', f(157): '${f(451)}', f(164): '${f(452)}', f(171): '${f(453)}', f(178): '${f(454)}', f(185): '${f(455)}',
    f(192): '${f(456)}', f(199): '${f(457)}', f(206): '${f(458)}', f(213): '${f(459)}', f(220): '${f(460)}', f(227): '${f(461)}',
    f(234): '${f(462)}', f(241): '${f(463)}', f(248): '${f(464)}', f(255): '${f(465)}', f(262): '${f(466)}', f(269): '${f(467)}',
    f(276): '${f(468)}', f(283): '${f(469)}', f(290): '${f(470)}', f(297): '${f(471)}', f(304): '${f(472)}', f(311): '${f(473)}',
    f(318): '${f(474)}', f(325): '${f(475)}', f(332): '${f(476)}', f(339): '${f(477)}', f(346): '${f(478)}', f(353): '${f(479)}',
    f(360): '${f(480)}', f(367): '${f(481)}', f(374): '${f(482)}', f(381): '${f(483)}', f(388): '${f(484)}', f(395): '${f(485)}',
    f(402): '${f(486)}', f(409): '${f(487)}', f(416): '${f(488)}', f(423): '${f(489)}', f(430): '${f(490)}', f(437): '${f(491)}',
    f(444): '${f(492)}', f(451): '${f(493)}', f(458): '${f(494)}', f(465): '${f(495)}', f(472): '${f(496)}', f(479): '${f(497)}',
    f(486): '${f(498)}', f(493): '${f(499)}', f(0): '${f(500)}', f(7): '${f(501)}', f(14): '${f(502)}', f(21): '${f(503)}',
    f(28): '${f(504)}', f(35): '${f(505)}', f(42): '${f(506)}', f(49): '${f(507)}', f(56): '${f(508)}', f(63): '${f(509)}',
    f(70): '${f(510)}', f(77): '${f(511)}', f(84): '${f(512)}', f(91): '${f(513)}', f(98): '${f(514)}', f(105): '${f(515)}',
    f(112): '${f(516)}', f(119): '${f(517)}', f(126): '${f(518)}', f(133): '${f(519)}', f(140): '${f(520)}', f(147): '${f(521)}',
    f(154): '${f(522)}', f(161): '${f(523)}', f(168): '${f(524)}', f(175): '${f(525)}', f(182): '${f(526)}', f(189): '${f(527)}',
    f(196): '${f(528)}', f(203): '${f(529)}', f(210): '${f(530)}', f(217): '${f(531)}', f(224): '${f(532)}', f(231): '${f(533)}',
    f(238): '${f(534)}', f(245): '${f(535)}', f(252): '${f(536)}', f(259): '${f(537)}', f(266): '${f(538)}', f(273): '${f(539)}',
    f(280): '${f(540)}', f(287): '${f(541)}', f(294): '${f(542)}', f(301): '${f(543)}', f(308): '${f(544)}', f(315): '${f(545)}',
    f(322): '${f(546)}', f(329): '${f(547)}', f(336): '${f(548)}', f(343): '${f(549)}', f(350): '${f(550)}', f(357): '${f(551)}',
    f(364): '${f(552)}', f(371): '${f(553)}', f(378): '${f(554)}', f(385): '${f(555)}', f(392): '${f(556)}', f(399): '${f(557)}',
    f(406): '${f(558)}', f(413): '${f(559)}', f(420): '${f(560)}', f(427): '${f(561)}', f(434): '${f(562)}', f(441): '${f(563)}',
    f(448): '${f(564)}', f(455): '${f(565)}', f(462): '${f(566)}', f(469): '${f(567)}', f(476): '${f(568)}', f(483): '${f(569)}',
    f(490): '${f(570)}', f(497): '${f(571)}', f(4): '${f(572)}', f(11): '${f(573)}', f(18): '${f(574)}', f(25): '${f(575)}',
    f(32): '${f(576)}', f(39): '${f(577)}', f(46): '${f(578)}', f(53): '${f(579)}', f(60): '${f(580)}', f(67): '${f(581)}',
    f(74): '${f(582)}', f(81): '${f(583)}', f(88): '${f(584)}', f(95): '${f(585)}', f(102): '${f(586)}', f(109): '${f(587)}',
    f(116): '${f(588)}', f(123): '${f(589)}', f(130): '${f(590)}', f(137): '${f(591)}', f(144): '${f(592)}', f(151): '${f(593)}',
    f(158): '${f(594)}', f(165): '${f(595)}', f(172): '${f(596)}', f(179): '${f(597)}', f(186): '${f(598)}', f(193): '${f(599)}',
    f(200): '${f(600)}', f(207): '${f(601)}', f(214): '${f(602)}', f(221): '${f(603)}', f(228): '${f(604)}', f(235): '${f(605)}',
    f(242): '${f(606)}', f(249): '${f(607)}', f(256): '${f(608)}', f(263): '${f(609)}', f(270): '${f(610)}', f(277): '${f(611)}',
    f(284): '${f(612)}', f(291): '${f(613)}', f(298): '${f(614)}', f(305): '${f(615)}', f(312): '${f(616)}', f(319): '${f(617)}',
    f(326): '${f(618)}', f(333): '${f(619)}', f(340): '${f(620)}', f(347): '${f(621)}', f(354): '${f(622)}', f(361): '${f(623)}',
    f(368): '${f(624)}', f(375): '${f(625)}', f(382): '${f(626)}', f(389): '${f(627)}', f(396): '${f(628)}', f(403): '${f(629)}',
    f(410): '${f(630)}', f(417): '${f(631)}', f(424): '${f(632)}', f(431): '${f(633)}', f(438): '${f(634)}', f(445): '${f(635)}',
    f(452): '${f(636)}', f(459): '${f(637)}', f(466): '${f(638)}', f(473): '${f(639)}', f(480): '${f(640)}', f(487): '${f(641)}',
    f(494): '${f(642)}', f(1): '${f(643)}', f(8): '${f(644)}', f(15): '${f(645)}', f(22): '${f(646)}', f(29): '${f(647)}',
    f(36): '${f(648)}', f(43): '${f(649)}', f(50): '${f(650)}', f(57): '${f(651)}', f(64): '${f(652)}', f(71): '${f(653)}',
    f(78): '${f(654)}', f(85): '${f(655)}', f(92): '${f(656)}', f(99): '${f(657)}', f(106): '${f(658)}', f(113): '${f(659)}',
    f(120): '${f(660)}', f(127): '${f(661)}', f(134): '${f(662)}', f(141): '${f(663)}', f(148): '${f(664)}', f(155): '${f(665)}',
    f(162): '${f(666)}', f(169): '${f(667)}', f(176): '${f(668)}', f(183): '${f(669)}', f(190): '${f(670)}', f(197): '${f(671)}',
    f(204): '${f(672)}', f(211): '${f(673)}', f(218): '${f(674)}', f(225): '${f(675)}', f(232): '${f(676)}', f(239): '${f(677)}',
    f(246): '${f(678)}', f(253): '${f(679)}', f(260): '${f(680)}', f(267): '${f(681)}', f(274): '${f(682)}', f(281): '${f(683)}',
    f(288): '${f(684)}', f(295): '${f(685)}', f(302): '${f(686)}', f(309): '${f(687)}', f(316): '${f(688)}', f(323): '${f(689)}',
    f(330): '${f(690)}', f(337): '${f(691)}', f(344): '${f(692)}', f(351): '${f(693)}', f(358): '${f(694)}', f(365): '${f(695)}',
    f(372): '${f(696)}', f(379): '${f(697)}', f(386): '${f(698)}', f(393): '${f(699)}',
    };

List<int> mixed(List<int> more, bool some) => [
    f(0), f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), f(9), f(10), f(11), f(12), f(13), f(14), f(15),
    f(16), f(17), f(18), f(19), f(20), f(21), f(22), f(23), f(24), f(25), f(26), f(27), f(28), f(29), f(30), f(31),
    f(32), f(33), f(34), f(35), f(36), f(37), f(38), f(39), f(40), f(41), f(42), f(43), f(44), f(45), f(46), f(47),
    f(48), f(49), f(50), f(51), f(52), f(53), f(54), f(55), f(56), f(57), f(58), f(59), f(60), f(61), f(62), f(63),
    f(64), f(65), f(66), f(67), f(68), f(69), f(70), f(71), f(72), f(73), f(74), f(75), f(76), f(77), f(78), f(79),
    f(80), f(81), f(82), f(83), f(84), f(85), f(86), f(87), f(88), f(89), f(90), f(91), f(92), f(93), f(94), f(95),
    f(96), f(97), f(98), f(99), f(100), f(101), f(102), f(103), f(104), f(105), f(106), f(107), f(108), f(109), f(110), f(111),
    f(112), f(113), f(114), f(115), f(116), f(117), f(118), f(119), f(120), f(121), f(122), f(123), f(124), f(125), f(126), f(127),
    f(128), f(129), f(130), f(131), f(132), f(133), f(134), f(135), f(136), f(137), f(138), f(139), f(140), f(141), f(142), f(143),
    f(144), f(145), f(146), f(147), f(148), f(149), f(150), f(151), f(152), f(153), f(154), f(155), f(156), f(157), f(158), f(159),
    f(160), f(161), f(162), f(163), f(164), f(165), f(166), f(167), f(168), f(169), f(170), f(171), f(172), f(173), f(174), f(175),
    f(176), f(177), f(178), f(179), f(180), f(181), f(182), f(183), f(184), f(185), f(186), f(187), f(188), f(189), f(190), f(191),
    f(192), f(193), f(194), f(195), f(196), f(197), f(198), f(199), f(200), f(201), f(202), f(203), f(204), f(205), f(206), f(207),
    f(208), f(209), f(210), f(211), f(212), f(213), f(214), f(215), f(216), f(217), f(218), f(219), f(220), f(221), f(222), f(223),
    f(224), f(225), f(226), f(227), f(228), f(229), f(230), f(231), f(232), f(233), f(234), f(235), f(236), f(237), f(238), f(239),
    f(240), f(241), f(242), f(243), f(244), f(245), f(246), f(247), f(248), f(249), f(250), f(251), f(252), f(253), f(254), f(255),
    f(256), f(257), f(258), f(259), f(260), f(261), f(262), f(263), f(264), f(265), f(266), f(267), f(268), f(269), f(270), f(271),
    f(272), f(273), f(274), f(275), f(276), f(277), f(278), f(279), f(280), f(281), f(282), f(283), f(284), f(285), f(286), f(287),
    f(288), f(289), f(290), f(291), f(292), f(293), f(294), f(295), f(296), f(297), f(298), f(299),
      if (some) f(-1) else f(-2),
      for (final x in more) f(x),
      ...more,
    f(300), f(301), f(302), f(303), f(304), f(305), f(306), f(307), f(308), f(309), f(310), f(311), f(312), f(313), f(314), f(315),
    f(316), f(317), f(318), f(319), f(320), f(321), f(322), f(323), f(324), f(325), f(326), f(327), f(328), f(329), f(330), f(331),
    f(332), f(333), f(334), f(335), f(336), f(337), f(338), f(339), f(340), f(341), f(342), f(343), f(344), f(345), f(346), f(347),
    f(348), f(349), f(350), f(351), f(352), f(353), f(354), f(355), f(356), f(357), f(358), f(359), f(360), f(361), f(362), f(363),
    f(364), f(365), f(366), f(367), f(368), f(369), f(370), f(371), f(372), f(373), f(374), f(375), f(376), f(377), f(378), f(379),
    f(380), f(381), f(382), f(383), f(384), f(385), f(386), f(387), f(388), f(389), f(390), f(391), f(392), f(393), f(394), f(395),
    f(396), f(397), f(398), f(399), f(400), f(401), f(402), f(403), f(404), f(405), f(406), f(407), f(408), f(409), f(410), f(411),
    f(412), f(413), f(414), f(415), f(416), f(417), f(418), f(419), f(420), f(421), f(422), f(423), f(424), f(425), f(426), f(427),
    f(428), f(429), f(430), f(431), f(432), f(433), f(434), f(435), f(436), f(437), f(438), f(439), f(440), f(441), f(442), f(443),
    f(444), f(445), f(446), f(447), f(448), f(449), f(450), f(451), f(452), f(453), f(454), f(455), f(456), f(457), f(458), f(459),
    f(460), f(461), f(462), f(463), f(464), f(465), f(466), f(467), f(468), f(469), f(470), f(471), f(472), f(473), f(474), f(475),
    f(476), f(477), f(478), f(479), f(480), f(481), f(482), f(483), f(484), f(485), f(486), f(487), f(488), f(489), f(490), f(491),
    f(492), f(493), f(494), f(495), f(496), f(497), f(498), f(499), f(500), f(501), f(502), f(503), f(504), f(505), f(506), f(507),
    f(508), f(509), f(510), f(511), f(512), f(513), f(514), f(515), f(516), f(517), f(518), f(519), f(520), f(521), f(522), f(523),
    f(524), f(525), f(526), f(527), f(528), f(529), f(530), f(531), f(532), f(533), f(534), f(535), f(536), f(537), f(538), f(539),
    f(540), f(541), f(542), f(543), f(544), f(545), f(546), f(547), f(548), f(549), f(550), f(551), f(552), f(553), f(554), f(555),
    f(556), f(557), f(558), f(559), f(560), f(561), f(562), f(563), f(564), f(565), f(566), f(567), f(568), f(569), f(570), f(571),
    f(572), f(573), f(574), f(575), f(576), f(577), f(578), f(579), f(580), f(581), f(582), f(583), f(584), f(585), f(586), f(587),
    f(588), f(589), f(590), f(591), f(592), f(593), f(594), f(595), f(596), f(597), f(598), f(599),
      ...?(some ? null : more),
    f(600), f(601), f(602), f(603), f(604), f(605), f(606), f(607), f(608), f(609), f(610), f(611), f(612), f(613), f(614), f(615),
    f(616), f(617), f(618), f(619), f(620), f(621), f(622), f(623), f(624), f(625), f(626), f(627), f(628), f(629), f(630), f(631),
    f(632), f(633), f(634), f(635), f(636), f(637), f(638), f(639), f(640), f(641), f(642), f(643), f(644), f(645), f(646), f(647),
    f(648), f(649), f(650), f(651), f(652), f(653), f(654), f(655), f(656), f(657), f(658), f(659), f(660), f(661), f(662), f(663),
    f(664), f(665), f(666), f(667), f(668), f(669), f(670), f(671), f(672), f(673), f(674), f(675), f(676), f(677), f(678), f(679),
    f(680), f(681), f(682), f(683), f(684), f(685), f(686), f(687), f(688), f(689), f(690), f(691), f(692), f(693), f(694), f(695),
    f(696), f(697), f(698), f(699), f(700), f(701), f(702), f(703), f(704), f(705), f(706), f(707), f(708), f(709), f(710), f(711),
    f(712), f(713), f(714), f(715), f(716), f(717), f(718), f(719), f(720), f(721), f(722), f(723), f(724), f(725), f(726), f(727),
    f(728), f(729), f(730), f(731), f(732), f(733), f(734), f(735), f(736), f(737), f(738), f(739), f(740), f(741), f(742), f(743),
    f(744), f(745), f(746), f(747), f(748), f(749), f(750), f(751), f(752), f(753), f(754), f(755), f(756), f(757), f(758), f(759),
    f(760), f(761), f(762), f(763), f(764), f(765), f(766), f(767), f(768), f(769), f(770), f(771), f(772), f(773), f(774), f(775),
    f(776), f(777), f(778), f(779), f(780), f(781), f(782), f(783), f(784), f(785), f(786), f(787), f(788), f(789), f(790), f(791),
    f(792), f(793), f(794), f(795), f(796), f(797), f(798), f(799), f(800), f(801), f(802), f(803), f(804), f(805), f(806), f(807),
    f(808), f(809), f(810), f(811), f(812), f(813), f(814), f(815), f(816), f(817), f(818), f(819), f(820), f(821), f(822), f(823),
    f(824), f(825), f(826), f(827), f(828), f(829), f(830), f(831), f(832), f(833), f(834), f(835), f(836), f(837), f(838), f(839),
    f(840), f(841), f(842), f(843), f(844), f(845), f(846), f(847), f(848), f(849), f(850), f(851), f(852), f(853), f(854), f(855),
    f(856), f(857), f(858), f(859), f(860), f(861), f(862), f(863), f(864), f(865), f(866), f(867), f(868), f(869), f(870), f(871),
    f(872), f(873), f(874), f(875), f(876), f(877), f(878), f(879), f(880), f(881), f(882), f(883), f(884), f(885), f(886), f(887),
    f(888), f(889), f(890), f(891), f(892), f(893), f(894), f(895), f(896), f(897), f(898), f(899),
    ];

Future<int> later(int k) async => k * 2;

Future<List<int>> awaited(int n) async => [
    n + f(0), n + f(1), n + f(2), n + f(3), n + f(4), n + f(5), n + f(6), await later(n), n + f(8), n + f(9), n + f(10), n + f(11), n + f(12), n + f(13), n + f(14), n + f(15),
    n + f(16), n + f(17), n + f(18), n + f(19), n + f(20), n + f(21), n + f(22), n + f(23), n + f(24), n + f(25), n + f(26), n + f(27), n + f(28), n + f(29), n + f(30), n + f(31),
    n + f(32), n + f(33), n + f(34), n + f(35), n + f(36), n + f(37), n + f(38), n + f(39), n + f(40), n + f(41), n + f(42), n + f(43), n + f(44), n + f(45), n + f(46), n + f(47),
    n + f(48), n + f(49), n + f(50), n + f(51), n + f(52), n + f(53), n + f(54), n + f(55), n + f(56), await later(n), n + f(58), n + f(59), n + f(60), n + f(61), n + f(62), n + f(63),
    n + f(64), n + f(65), n + f(66), n + f(67), n + f(68), n + f(69), n + f(70), n + f(71), n + f(72), n + f(73), n + f(74), n + f(75), n + f(76), n + f(77), n + f(78), n + f(79),
    n + f(80), n + f(81), n + f(82), n + f(83), n + f(84), n + f(85), n + f(86), n + f(87), n + f(88), n + f(89), n + f(90), n + f(91), n + f(92), n + f(93), n + f(94), n + f(95),
    n + f(96), n + f(97), n + f(98), n + f(99), n + f(100), n + f(101), n + f(102), n + f(103), n + f(104), n + f(105), n + f(106), await later(n), n + f(108), n + f(109), n + f(110), n + f(111),
    n + f(112), n + f(113), n + f(114), n + f(115), n + f(116), n + f(117), n + f(118), n + f(119), n + f(120), n + f(121), n + f(122), n + f(123), n + f(124), n + f(125), n + f(126), n + f(127),
    n + f(128), n + f(129), n + f(130), n + f(131), n + f(132), n + f(133), n + f(134), n + f(135), n + f(136), n + f(137), n + f(138), n + f(139), n + f(140), n + f(141), n + f(142), n + f(143),
    n + f(144), n + f(145), n + f(146), n + f(147), n + f(148), n + f(149), n + f(150), n + f(151), n + f(152), n + f(153), n + f(154), n + f(155), n + f(156), await later(n), n + f(158), n + f(159),
    n + f(160), n + f(161), n + f(162), n + f(163), n + f(164), n + f(165), n + f(166), n + f(167), n + f(168), n + f(169), n + f(170), n + f(171), n + f(172), n + f(173), n + f(174), n + f(175),
    n + f(176), n + f(177), n + f(178), n + f(179), n + f(180), n + f(181), n + f(182), n + f(183), n + f(184), n + f(185), n + f(186), n + f(187), n + f(188), n + f(189), n + f(190), n + f(191),
    n + f(192), n + f(193), n + f(194), n + f(195), n + f(196), n + f(197), n + f(198), n + f(199), n + f(200), n + f(201), n + f(202), n + f(203), n + f(204), n + f(205), n + f(206), await later(n),
    n + f(208), n + f(209), n + f(210), n + f(211), n + f(212), n + f(213), n + f(214), n + f(215), n + f(216), n + f(217), n + f(218), n + f(219), n + f(220), n + f(221), n + f(222), n + f(223),
    n + f(224), n + f(225), n + f(226), n + f(227), n + f(228), n + f(229), n + f(230), n + f(231), n + f(232), n + f(233), n + f(234), n + f(235), n + f(236), n + f(237), n + f(238), n + f(239),
    n + f(240), n + f(241), n + f(242), n + f(243), n + f(244), n + f(245), n + f(246), n + f(247), n + f(248), n + f(249), n + f(250), n + f(251), n + f(252), n + f(253), n + f(254), n + f(255),
    n + f(256), await later(n), n + f(258), n + f(259), n + f(260), n + f(261), n + f(262), n + f(263), n + f(264), n + f(265), n + f(266), n + f(267), n + f(268), n + f(269), n + f(270), n + f(271),
    n + f(272), n + f(273), n + f(274), n + f(275), n + f(276), n + f(277), n + f(278), n + f(279), n + f(280), n + f(281), n + f(282), n + f(283), n + f(284), n + f(285), n + f(286), n + f(287),
    n + f(288), n + f(289), n + f(290), n + f(291), n + f(292), n + f(293), n + f(294), n + f(295), n + f(296), n + f(297), n + f(298), n + f(299), n + f(300), n + f(301), n + f(302), n + f(303),
    n + f(304), n + f(305), n + f(306), await later(n), n + f(308), n + f(309), n + f(310), n + f(311), n + f(312), n + f(313), n + f(314), n + f(315), n + f(316), n + f(317), n + f(318), n + f(319),
    n + f(320), n + f(321), n + f(322), n + f(323), n + f(324), n + f(325), n + f(326), n + f(327), n + f(328), n + f(329), n + f(330), n + f(331), n + f(332), n + f(333), n + f(334), n + f(335),
    n + f(336), n + f(337), n + f(338), n + f(339), n + f(340), n + f(341), n + f(342), n + f(343), n + f(344), n + f(345), n + f(346), n + f(347), n + f(348), n + f(349), n + f(350), n + f(351),
    n + f(352), n + f(353), n + f(354), n + f(355), n + f(356), await later(n), n + f(358), n + f(359), n + f(360), n + f(361), n + f(362), n + f(363), n + f(364), n + f(365), n + f(366), n + f(367),
    n + f(368), n + f(369), n + f(370), n + f(371), n + f(372), n + f(373), n + f(374), n + f(375), n + f(376), n + f(377), n + f(378), n + f(379), n + f(380), n + f(381), n + f(382), n + f(383),
    n + f(384), n + f(385), n + f(386), n + f(387), n + f(388), n + f(389), n + f(390), n + f(391), n + f(392), n + f(393), n + f(394), n + f(395), n + f(396), n + f(397), n + f(398), n + f(399),
    ];

/// A long body of a loop, with every way out of it.
int loop(int times) {
  var sum = 0;
  for (var i = 0; i < times; i++) {
    final list = [
      sum + f(0), i + 1, i + 2, sum + f(3), i + 4, i + 5, sum + f(6), i + 7, i + 8, sum + f(9), i + 10, i + 11, sum + f(12), i + 13, i + 14, sum + f(15),
      i + 16, i + 17, sum + f(18), i + 19, i + 20, sum + f(21), i + 22, i + 23, sum + f(24), i + 25, i + 26, sum + f(27), i + 28, i + 29, sum + f(30), i + 31,
      i + 32, sum + f(33), i + 34, i + 35, sum + f(36), i + 37, i + 38, sum + f(39), i + 40, i + 41, sum + f(42), i + 43, i + 44, sum + f(45), i + 46, i + 47,
      sum + f(48), i + 49, i + 50, sum + f(51), i + 52, i + 53, sum + f(54), i + 55, i + 56, sum + f(57), i + 58, i + 59, sum + f(60), i + 61, i + 62, sum + f(63),
      i + 64, i + 65, sum + f(66), i + 67, i + 68, sum + f(69), i + 70, i + 71, sum + f(72), i + 73, i + 74, sum + f(75), i + 76, i + 77, sum + f(78), i + 79,
      i + 80, sum + f(81), i + 82, i + 83, sum + f(84), i + 85, i + 86, sum + f(87), i + 88, i + 89, sum + f(90), i + 91, i + 92, sum + f(93), i + 94, i + 95,
      sum + f(96), i + 97, i + 98, sum + f(99), i + 100, i + 101, sum + f(102), i + 103, i + 104, sum + f(105), i + 106, i + 107, sum + f(108), i + 109, i + 110, sum + f(111),
      i + 112, i + 113, sum + f(114), i + 115, i + 116, sum + f(117), i + 118, i + 119, sum + f(120), i + 121, i + 122, sum + f(123), i + 124, i + 125, sum + f(126), i + 127,
      i + 128, sum + f(129), i + 130, i + 131, sum + f(132), i + 133, i + 134, sum + f(135), i + 136, i + 137, sum + f(138), i + 139, i + 140, sum + f(141), i + 142, i + 143,
      sum + f(144), i + 145, i + 146, sum + f(147), i + 148, i + 149, sum + f(150), i + 151, i + 152, sum + f(153), i + 154, i + 155, sum + f(156), i + 157, i + 158, sum + f(159),
      i + 160, i + 161, sum + f(162), i + 163, i + 164, sum + f(165), i + 166, i + 167, sum + f(168), i + 169, i + 170, sum + f(171), i + 172, i + 173, sum + f(174), i + 175,
      i + 176, sum + f(177), i + 178, i + 179, sum + f(180), i + 181, i + 182, sum + f(183), i + 184, i + 185, sum + f(186), i + 187, i + 188, sum + f(189), i + 190, i + 191,
      sum + f(192), i + 193, i + 194, sum + f(195), i + 196, i + 197, sum + f(198), i + 199, i + 200, sum + f(201), i + 202, i + 203, sum + f(204), i + 205, i + 206, sum + f(207),
      i + 208, i + 209, sum + f(210), i + 211, i + 212, sum + f(213), i + 214, i + 215, sum + f(216), i + 217, i + 218, sum + f(219), i + 220, i + 221, sum + f(222), i + 223,
      i + 224, sum + f(225), i + 226, i + 227, sum + f(228), i + 229, i + 230, sum + f(231), i + 232, i + 233, sum + f(234), i + 235, i + 236, sum + f(237), i + 238, i + 239,
      sum + f(240), i + 241, i + 242, sum + f(243), i + 244, i + 245, sum + f(246), i + 247, i + 248, sum + f(249), i + 250, i + 251, sum + f(252), i + 253, i + 254, sum + f(255),
      i + 256, i + 257, sum + f(258), i + 259, i + 260, sum + f(261), i + 262, i + 263, sum + f(264), i + 265, i + 266, sum + f(267), i + 268, i + 269, sum + f(270), i + 271,
      i + 272, sum + f(273), i + 274, i + 275, sum + f(276), i + 277, i + 278, sum + f(279), i + 280, i + 281, sum + f(282), i + 283, i + 284, sum + f(285), i + 286, i + 287,
      sum + f(288), i + 289, i + 290, sum + f(291), i + 292, i + 293, sum + f(294), i + 295, i + 296, sum + f(297), i + 298, i + 299, sum + f(300), i + 301, i + 302, sum + f(303),
      i + 304, i + 305, sum + f(306), i + 307, i + 308, sum + f(309), i + 310, i + 311, sum + f(312), i + 313, i + 314, sum + f(315), i + 316, i + 317, sum + f(318), i + 319,
      i + 320, sum + f(321), i + 322, i + 323, sum + f(324), i + 325, i + 326, sum + f(327), i + 328, i + 329, sum + f(330), i + 331, i + 332, sum + f(333), i + 334, i + 335,
      sum + f(336), i + 337, i + 338, sum + f(339), i + 340, i + 341, sum + f(342), i + 343, i + 344, sum + f(345), i + 346, i + 347, sum + f(348), i + 349, i + 350, sum + f(351),
      i + 352, i + 353, sum + f(354), i + 355, i + 356, sum + f(357), i + 358, i + 359, sum + f(360), i + 361, i + 362, sum + f(363), i + 364, i + 365, sum + f(366), i + 367,
      i + 368, sum + f(369), i + 370, i + 371, sum + f(372), i + 373, i + 374, sum + f(375), i + 376, i + 377, sum + f(378), i + 379, i + 380, sum + f(381), i + 382, i + 383,
      sum + f(384), i + 385, i + 386, sum + f(387), i + 388, i + 389, sum + f(390), i + 391, i + 392, sum + f(393), i + 394, i + 395, sum + f(396), i + 397, i + 398, sum + f(399),
      i + 400, i + 401, sum + f(402), i + 403, i + 404, sum + f(405), i + 406, i + 407, sum + f(408), i + 409, i + 410, sum + f(411), i + 412, i + 413, sum + f(414), i + 415,
      i + 416, sum + f(417), i + 418, i + 419, sum + f(420), i + 421, i + 422, sum + f(423), i + 424, i + 425, sum + f(426), i + 427, i + 428, sum + f(429), i + 430, i + 431,
      sum + f(432), i + 433, i + 434, sum + f(435), i + 436, i + 437, sum + f(438), i + 439, i + 440, sum + f(441), i + 442, i + 443, sum + f(444), i + 445, i + 446, sum + f(447),
      i + 448, i + 449, sum + f(450), i + 451, i + 452, sum + f(453), i + 454, i + 455, sum + f(456), i + 457, i + 458, sum + f(459), i + 460, i + 461, sum + f(462), i + 463,
      i + 464, sum + f(465), i + 466, i + 467, sum + f(468), i + 469, i + 470, sum + f(471), i + 472, i + 473, sum + f(474), i + 475, i + 476, sum + f(477), i + 478, i + 479,
      sum + f(480), i + 481, i + 482, sum + f(483), i + 484, i + 485, sum + f(486), i + 487, i + 488, sum + f(489), i + 490, i + 491, sum + f(492), i + 493, i + 494, sum + f(495),
      i + 496, i + 497, sum + f(498), i + 499, i + 500, sum + f(501), i + 502, i + 503, sum + f(504), i + 505, i + 506, sum + f(507), i + 508, i + 509, sum + f(510), i + 511,
      i + 512, sum + f(513), i + 514, i + 515, sum + f(516), i + 517, i + 518, sum + f(519), i + 520, i + 521, sum + f(522), i + 523, i + 524, sum + f(525), i + 526, i + 527,
      sum + f(528), i + 529, i + 530, sum + f(531), i + 532, i + 533, sum + f(534), i + 535, i + 536, sum + f(537), i + 538, i + 539, sum + f(540), i + 541, i + 542, sum + f(543),
      i + 544, i + 545, sum + f(546), i + 547, i + 548, sum + f(549), i + 550, i + 551, sum + f(552), i + 553, i + 554, sum + f(555), i + 556, i + 557, sum + f(558), i + 559,
      i + 560, sum + f(561), i + 562, i + 563, sum + f(564), i + 565, i + 566, sum + f(567), i + 568, i + 569, sum + f(570), i + 571, i + 572, sum + f(573), i + 574, i + 575,
      sum + f(576), i + 577, i + 578, sum + f(579), i + 580, i + 581, sum + f(582), i + 583, i + 584, sum + f(585), i + 586, i + 587, sum + f(588), i + 589, i + 590, sum + f(591),
      i + 592, i + 593, sum + f(594), i + 595, i + 596, sum + f(597), i + 598, i + 599, sum + f(600), i + 601, i + 602, sum + f(603), i + 604, i + 605, sum + f(606), i + 607,
      i + 608, sum + f(609), i + 610, i + 611, sum + f(612), i + 613, i + 614, sum + f(615), i + 616, i + 617, sum + f(618), i + 619, i + 620, sum + f(621), i + 622, i + 623,
      sum + f(624), i + 625, i + 626, sum + f(627), i + 628, i + 629, sum + f(630), i + 631, i + 632, sum + f(633), i + 634, i + 635, sum + f(636), i + 637, i + 638, sum + f(639),
      i + 640, i + 641, sum + f(642), i + 643, i + 644, sum + f(645), i + 646, i + 647, sum + f(648), i + 649, i + 650, sum + f(651), i + 652, i + 653, sum + f(654), i + 655,
      i + 656, sum + f(657), i + 658, i + 659, sum + f(660), i + 661, i + 662, sum + f(663), i + 664, i + 665, sum + f(666), i + 667, i + 668, sum + f(669), i + 670, i + 671,
      sum + f(672), i + 673, i + 674, sum + f(675), i + 676, i + 677, sum + f(678), i + 679, i + 680, sum + f(681), i + 682, i + 683, sum + f(684), i + 685, i + 686, sum + f(687),
      i + 688, i + 689, sum + f(690), i + 691, i + 692, sum + f(693), i + 694, i + 695, sum + f(696), i + 697, i + 698, sum + f(699),
    ];
    sum = (sum + list[i] + list.last) & 0xffffff;
    if (sum % 11 == 3) continue;
    if (i == 9) break;
    if (sum % 101 == 5) return -sum;
  }
  return sum;
}

/// Many statements instead of a literal.
double line(double a, int n) {
  var b = a, c = 1.0;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  b += c * n;
  c = b / (c + 2);
  if (b > 1e6) b = c;
  n = f(n % 97);
  a -= b;
  c += a.abs() % 3;
  return a + b + c + n;
}

String attempt(Object? Function() g) {
  log = 0;
  try {
    final r = g();
    return '${r is Iterable<Object?> ? short(r) : r} log $log';
  } catch (e) {
    return 'caught $e log $log';
  }
}

Future<void> main() async {
  for (final at in [-1, 0, 5, 450, 699]) {
    bad = at;
    print(attempt(calls));
    print(attempt(handled));
    print(attempt(() => map(1).entries.map((e) => '${e.key}=${e.value}')));
    print(attempt(() => mixed([3, 1, 2], at.isEven)));
    print(attempt(() => loop(12)));
    print(attempt(() => line(2.5, 40)));
    log = 0;
    try {
      print(short(await awaited(3)));
    } catch (e) {
      print('async $e $log');
    }
  }
  bad = -1;
  print(attempt(() => written(1)));
  for (var i = 0; i < 40; i++) {
    final boxes = objects(i);
    if (boxes.any((b) => b.data.length != b.v % 7 || b.data.any((x) => x != b.v))) print('lost $i');
    if (i == 39) print(short(boxes));
  }
  final counter = Counter<String>();
  print('${short(counter.all('x', 'y'))} ${counter.total}');
}
